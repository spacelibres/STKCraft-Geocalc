import importlib.util
import unittest
import json
from copy import deepcopy
from decimal import Decimal
from pathlib import Path
from unittest.mock import patch
import urllib.error

spec = importlib.util.spec_from_file_location('nasa_compare', Path(__file__).parents[1] / 'nasa' / 'compare.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class ComparisonTests(unittest.TestCase):
    def test_cassini_requires_matching_context(self):
        for op in ('gf_target_in_instrument_fov_search', 'gf_ray_in_fov_search'):
            examples = json.loads((Path(__file__).parents[1]/'lib/examples.json').read_bytes())
            e = next(x for x in examples if x['operation']==op)
            p = dict(e['parameters'], confinement=[e['window']])
            for instrument, sets in [(None,[1]),(-82361,[1]),(-82360,[2])]:
                with self.assertRaises(NotImplementedError):
                    module.payload_for(op,p,sets,instrument)
            with self.assertRaises(NotImplementedError):
                module.payload_for(op,dict(p,observer=399),[1],-82360)
            request = module.payload_for(op,p,[1],-82360)
            self.assertEqual(request['kernels'][0]['id'],5)
            self.assertEqual(request['instrument'],'CASSINI_ISS_NAC')


    def test_state_payload_preserves_request(self):
        payload = module.payload_for('state_vector', {'target': 301, 'observer': 399, 'epoch_et': 0, 'correction': 'LT+S'}, [1])
        self.assertEqual(payload['target'], '301')
        self.assertEqual(payload['aberrationCorrection'], 'LT+S')
        self.assertEqual(payload['times'], ['0.0'])
        self.assertEqual(payload['kernels'], [{'type': 'KERNEL_SET', 'id': 1}])

    def test_orbital_elements_payload_does_not_require_observer(self):
        payload = module.payload_for('osculating_elements', {'target':301, 'center':399, 'epoch_et':0}, [1])
        self.assertEqual(payload['orbitingBody'], '301')
        self.assertEqual(payload['centerBody'], '399')
        self.assertNotIn('observer', payload)

    def test_finder_mapping_preserves_condition_and_windows(self):
        params = {'target':301,'observer':399,'confinement':[{'start':0,'end':10}], 'step_seconds':1,'relation':'>','reference':0,'coordinate_system':'LATITUDINAL','coordinate':'LONGITUDE'}
        payload = module.payload_for('gf_coordinate_search',params,[1])
        self.assertEqual(payload['intervals'],[{'startTime':'0','endTime':'10'}])
        self.assertEqual(payload['condition']['coordinateSystem'],'LATITUDINAL')
        params.pop('relation')
        self.assertEqual(module.payload_for('gf_coordinate_search',params,[1])['condition']['relationalCondition'], '>')
        params['filter'] = True
        with self.assertRaises(NotImplementedError): module.payload_for('gf_coordinate_search',params,[1])

    def test_exact_serialized_comparison_and_unmapped(self):
        local = {'columns': ['epoch_et', 'x_km'], 'rows': [[0, -291608.3847334454]]}
        remote = {'columns': [{'outputID':'DATE'}, {'outputID':'X'}, {'outputID':'UNKNOWN'}], 'rows': [[0, Decimal('-291608.38473345'), 9]]}
        result = module.compare('state_vector', local, remote)
        self.assertEqual(result['status'], 'schema_mismatch')
        remote = capture('wgc-calculators/state-object')
        local = {'columns':[module.MAPS['state_vector'][c['outputID']] for c in remote['columns']],
                 'rows':[[Decimal(str(v)) for v in remote['rows'][0]]]}
        self.assertEqual(module.compare('state_vector',local,remote)['status'],'display_match')
        remote['rows'][0][3] += Decimal('0.00000001')
        self.assertEqual(module.compare('state_vector', local, remote)['status'], 'difference')

    def test_endpoint_validation_rejects_untrusted_or_insecure_hosts(self):
        for url in ['http://wgc2.jpl.nasa.gov/webgeocalc/api', 'https://nasa.gov.evil.test/api', 'https://evil.test/api', 'https://u:p@wgc2.jpl.nasa.gov/api']:
            with self.assertRaises(ValueError): module.validate_url(url)
        self.assertEqual(module.validate_url('https://wgc2.jpl.nasa.gov:8443/webgeocalc/api'), 'https://wgc2.jpl.nasa.gov:8443/webgeocalc/api')

    def test_transport_failure_uses_next_configured_nasa_endpoint(self):
        configured = [{'name':'first','url':'https://wgc2.jpl.nasa.gov:8443/webgeocalc/api','kernel_sets':[1]}, {'name':'second','url':'https://wgc.jpl.nasa.gov:8443/webgeocalc/api','kernel_sets':[2]}]
        response = {'status':'OK', 'columns':[{'outputID':'DATE'}], 'rows':[[0]]}
        request = {'operation':'state_vector','parameters':{'target':301,'observer':399,'epoch_et':0},'local':{'columns':['epoch_et'],'rows':[[0]]}}
        with patch.object(module, 'endpoints', return_value=configured), patch.object(module.wgc.Wgc, 'run', side_effect=[urllib.error.URLError('offline'),response]):
            result = module.main(request)
        self.assertEqual(result['endpoint'],'second')
        self.assertEqual(result['kernel_sets'],[2])
        self.assertEqual(len(result['attempts']),1)

    def test_application_rejection_does_not_retry_on_another_endpoint(self):
        configured = [{'name':'first','url':'https://wgc2.jpl.nasa.gov:8443/webgeocalc/api','kernel_sets':[1]}, {'name':'second','url':'https://wgc.jpl.nasa.gov:8443/webgeocalc/api','kernel_sets':[2]}]
        request = {'operation':'state_vector','parameters':{'target':301,'observer':399,'epoch_et':0},'local':{}}
        with patch.object(module, 'endpoints', return_value=configured), patch.object(module.wgc.Wgc, 'run', side_effect=RuntimeError('invalid request')) as run:
            result = module.main(request)
        self.assertEqual(result['status'],'error')
        self.assertEqual(run.call_count,1)

    def test_unsupported_is_not_misreported_as_match(self):
        with self.assertRaises(NotImplementedError): module.payload_for('unknown', {}, [1])

def capture(file, width=None):
    path = module.ROOT / 'docs/reference' / (file + '.jsonl')
    for line in path.read_text(encoding='utf8').splitlines():
        result = json.loads(json.loads(line)['raw_response'], parse_float=Decimal)
        if result.get('rows') and (width is None or len(result['columns']) == width):
            return {'columns': result['columns'], 'rows': result['rows'][:1]}
    raise AssertionError(file)


class SchemaTests(unittest.TestCase):
    def setUp(self):
        self.remote = capture('wgc-finders/finder-distance')
        self.local = {'columns': ['start_et','end_et','duration'],
                      'rows': [[651217.8241794102,2370468.738158972,1719250.9139795618]]}

    def status(self, remote, local=None):
        return module.compare('gf_distance_search', self.local if local is None else local, remote)['status']

    def test_finder_contract(self):
        self.assertEqual(self.status(self.remote), 'display_match')
        for index, key, value in [(0,'name','Stop Time'),(1,'type','NUMBER'),
                                  (2,'units','km'),(2,'outputID','DATE')]:
            with self.subTest(key=key):
                damaged = deepcopy(self.remote)
                damaged['columns'][index][key] = value
                self.assertEqual(self.status(damaged), 'schema_mismatch')

    def test_partial_or_malformed_tables_never_match(self):
        for table in [self.remote, self.local]:
            for change in ['truncate','duplicate','short','long','nan','bool','missing','swap']:
                with self.subTest(change=change, remote=table is self.remote):
                    bad = deepcopy(table)
                    cols, row = bad['columns'], bad['rows'][0]
                    if change == 'truncate': del cols[1:], row[1:]
                    if change == 'duplicate': cols[1] = cols[0]
                    if change == 'short': row.pop()
                    if change == 'long': row.append(0)
                    if change == 'nan': row[2] = float('nan')
                    if change == 'bool': row[2] = True
                    if change == 'missing': del bad['rows']
                    if change == 'swap': cols.reverse(); row.reverse()
                    result = self.status(bad) if table is self.remote else self.status(self.remote,bad)
                    self.assertNotEqual(result, 'display_match')

    def test_failure_modes(self):
        self.assertEqual(self.status(dict(self.remote,rows=[])), 'difference')
        for invalid in (float('inf'),float('-inf'),float('nan'),False,None,'1.0'):
            bad = deepcopy(self.remote)
            bad['rows'][0][2] = invalid
            self.assertEqual(self.status(bad), 'schema_mismatch')
        forged = deepcopy(self.remote)
        forged['rows'][0][0] = 'NaN'
        self.assertEqual(self.status(forged), 'schema_mismatch')

    def test_empty_requires_explicit_tables(self):
        self.assertNotEqual(self.status({}, {}), 'display_match')
        self.assertEqual(self.status(dict(self.remote,rows=[]),dict(self.local,rows=[])), 'empty_match')

    def test_date_only_state_and_time_cannot_pass(self):
        for op, field, label in [('state_vector','epoch_et','DATE'),('utc_to_et','et','DATE2')]:
            result = module.compare(op, {'columns':[field],'rows':[[0]]},
                                    {'columns':[{'outputID':label}],'rows':[[0]]})
            self.assertNotEqual(result['status'],'display_match')

    def test_retained_calculator_contracts_and_missing_fields(self):
        for op, file, width in [('state_vector','state-object',11),('angular_size','angular-size',2),
                                ('angular_size','angular-size',3),('phase_angle','phase-angle',2),
                                ('angular_separation','separation-objects',2),('osculating_elements','orbital-elements',13)]:
            remote = capture('wgc-calculators/'+file,width)
            names = [module.MAPS[op][c['outputID']] for c in remote['columns']]
            # Identity control for the serializer and schema only, not a numerical oracle.
            local = {'columns':names,'rows':[[Decimal(str(v)) for v in remote['rows'][0]]]}
            with self.subTest(op=op,width=width):
                self.assertEqual(module.compare(op,local,remote)['status'],'display_match')
                for i in range(width):
                    bad = deepcopy(remote)
                    bad['columns'].pop(i)
                    bad['rows'][0].pop(i)
                    self.assertNotEqual(module.compare(op,local,bad)['status'],'display_match')

if __name__ == '__main__': unittest.main()
