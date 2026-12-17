import importlib.util
from pathlib import Path
import unittest
import tempfile
import json
import io
from contextlib import redirect_stdout
from types import SimpleNamespace
from unittest.mock import patch

spec=importlib.util.spec_from_file_location('strict_gate',Path(__file__).resolve().parents[1]/'verify_strict.py')
gate=importlib.util.module_from_spec(spec);spec.loader.exec_module(gate)

class StrictGate(unittest.TestCase):
    def test_failed_python_precheck_stops_before_expensive_rust_tests(self):
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp)
            (root/'docs/reference').mkdir(parents=True)
            (root/'docs/reference/CSPICE_N0067.json').write_text('{}')
            dest=root/'reports'
            results=[SimpleNamespace(returncode=0,stdout=''),
                     SimpleNamespace(returncode=1,stdout='failed precheck')]
            with patch.object(gate,'ROOT',root), patch.object(gate,'DEST',dest), \
                 patch.object(gate,'audit_reference_files',return_value=[]), \
                 patch.object(gate,'pinned_kernel_records',return_value=[]), \
                 patch.object(gate,'time_dependency',return_value={'source_kind':'registry'}), \
                 patch.object(gate,'source_manifest',return_value={'source':'hash'}), \
                 patch.object(gate.subprocess,'run',side_effect=results) as run, \
                 patch.object(gate.sys,'argv',['verify_strict.py']):
                with redirect_stdout(io.StringIO()):
                    self.assertEqual(gate.main(),1)
            report=json.loads((dest/'report.json').read_text())
            self.assertEqual(run.call_count,2)
            self.assertEqual([c['name'] for c in report['checks']],['format','python-verifier'])
            self.assertFalse(report['local_gate_passed'])

    def test_rust_gates_serialize_without_hiding_diagnostics(self):
        for release in (False,True):
            command=gate.rust_test_command(release)
            self.assertIn('--nocapture',command)
            self.assertIn('--test-threads=1',command)
            self.assertEqual('--release' in command,release)
            self.assertIn('--no-fail-fast',command)
    def valid(self):
        return '\n'.join(f'test unit::{name} ... ok' for name in gate.REQUIRED_TESTS)+'\ntest result: ok. 123 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n'
    def test_complete_executed_battery(self):
        counts,failures=gate.audit_rust_output(self.valid())
        self.assertEqual(counts,dict(passed=123,failed=0,ignored=0));self.assertEqual(failures,[])
    def test_empty_battery_fails(self):
        self.assertTrue(gate.audit_rust_output('')[1])
    def test_skipped_tests_fail(self):
        self.assertTrue(gate.audit_rust_output(self.valid()+'\nskipping missing kernel')[1])
    def test_ignored_tests_fail(self):
        self.assertTrue(gate.audit_rust_output(self.valid().replace('0 ignored','1 ignored'))[1])
    def test_missing_required_exact_case_fails(self):
        self.assertTrue(gate.audit_rust_output(self.valid().replace(gate.REQUIRED_TESTS[0],'different_test'))[1])
    def test_failed_result_fails(self):
        self.assertTrue(gate.audit_rust_output(self.valid().replace('0 failed','1 failed'))[1])
    def test_native_diagnostics_can_interleave_before_success(self):
        name=gate.REQUIRED_TESTS[0]
        output=self.valid().replace(f'{name} ... ok',f'{name} ... EDLIMB 0 differences, max0\nok')
        self.assertEqual(gate.audit_rust_output(output)[1],[])
    def test_numeric_diagnostic_can_touch_test_prefix(self):
        name=gate.REQUIRED_TESTS[0]
        output=self.valid().replace(f'test unit::{name} ... ok',f'324test unit::{name} ... ok')
        self.assertEqual(gate.audit_rust_output(output)[1],[])
    def test_attached_prefix_cannot_hide_failure(self):
        name=gate.REQUIRED_TESTS[0]
        output='324test unit::'+name+' ... FAILED\n'+self.valid()
        self.assertTrue(gate.audit_rust_output(output)[1])
    def test_interleaved_failure_cannot_be_accepted(self):
        name=gate.REQUIRED_TESTS[0]
        output=self.valid().replace(f'{name} ... ok',f'{name} ... native diagnostics\nFAILED')
        self.assertTrue(gate.audit_rust_output(output)[1])
    def test_next_test_success_cannot_complete_a_missing_status(self):
        name=gate.REQUIRED_TESTS[0]
        output=self.valid().replace(f'{name} ... ok',f'{name} ... native diagnostics')
        self.assertTrue(gate.audit_rust_output(output)[1])
    def test_diagnostic_success_cannot_hide_a_failed_status(self):
        name=gate.REQUIRED_TESTS[0]
        output=self.valid().replace(f'{name} ... ok',f'{name} ... native diagnostics\nok\nFAILED')
        self.assertTrue(gate.audit_rust_output(output)[1])
    def test_similarly_suffixed_name_cannot_replace_a_required_test(self):
        name=gate.REQUIRED_TESTS[0]
        self.assertTrue(gate.audit_rust_output(self.valid().replace(name,'unrelated_'+name))[1])
    def test_later_success_cannot_hide_an_earlier_required_failure(self):
        name=gate.REQUIRED_TESTS[0]
        output=f'test unit::{name} ... FAILED\n'+self.valid()
        self.assertTrue(gate.audit_rust_output(output)[1])

class ReferenceProvenance(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name);source=self.root/'target/reference/n0067/cspice/src/cspice'
        source.mkdir(parents=True);(source/'spkgeo.c').write_bytes(b'independent reference')
        archive=self.root/'target/reference/cspice-n0067.zip';archive.write_bytes(b'archive')
        binary=self.root/'cspice.dll';binary.write_bytes(b'native binary')
        self.manifest={'toolkit':'CSPICE N0067','C_source_count':1,
            'archive_sha256':gate.digest(archive),
            'reference_source_sha256':{'spkgeo.c':gate.digest(source/'spkgeo.c')},
            'reference_binary':{'path':str(binary),'sha256':gate.digest(binary),'toolkit_version':'CSPICE_N0067'}}
    def test_pinned_reference_files_pass(self):
        self.assertEqual(gate.audit_reference_files(self.manifest,self.root),[])
    def test_modified_native_binary_fails(self):
        Path(self.manifest['reference_binary']['path']).write_bytes(b'other binary')
        self.assertTrue(gate.audit_reference_files(self.manifest,self.root))
    def test_missing_or_modified_source_fails(self):
        (self.root/'target/reference/n0067/cspice/src/cspice/spkgeo.c').unlink()
        self.assertTrue(gate.audit_reference_files(self.manifest,self.root))
    def test_empty_source_provenance_fails(self):
        self.manifest['reference_source_sha256']={}
        self.assertTrue(gate.audit_reference_files(self.manifest,self.root))

    def test_runtime_binary_override_is_still_hash_checked(self):
        alternate=self.root/'alternate.dll';alternate.write_bytes(b'changed binary')
        with patch.dict('os.environ',{'STKCRAFT_REFERENCE_DLL':str(alternate)}):
            self.assertTrue(gate.audit_reference_files(self.manifest,self.root))

class SourceInventory(unittest.TestCase):
    def test_web_presentation_is_hashed_but_generated_dependencies_are_not(self):
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp)
            (root/'Cargo.toml').write_text('metadata')
            for name in ['web/components/View.tsx','web/lib/locale.json','web/node_modules/dependency/index.ts','web/.next/types/routes.d.ts','web/native/target/generated.rs']:
                path=root/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text('source')
            dependency=root/'registry';(dependency/'src').mkdir(parents=True)
            (dependency/'Cargo.toml').write_text('dependency');(dependency/'src/lib.rs').write_text('source')
            with patch.object(gate,'ROOT',root),patch.object(gate,'time_dependency',return_value={'version':'0.2.0','manifest_path':str(dependency/'Cargo.toml')}):
                inventory={key.replace('\\','/'):value for key,value in gate.source_manifest().items()}
            self.assertIn('web/components/View.tsx',inventory)
            self.assertIn('web/lib/locale.json',inventory)
            self.assertFalse(any('node_modules' in key or '/.next/' in key or '/target/' in key for key in inventory))

    def test_generated_python_cache_is_not_source_but_original_captures_are(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root/'Cargo.toml').write_text('package metadata')
            (root/'Cargo.lock').write_text('lock metadata')
            (root/'docs/reference/__pycache__').mkdir(parents=True)
            (root/'docs/reference/__pycache__/capture.cpython-311.pyc').write_bytes(b'generated')
            (root/'docs/reference/capture.bin').write_bytes(b'original native output\r\n')
            (root/'docs/reference/capture.log').write_bytes(b'original native diagnostics\r\n')
            dependency = root/'registry'; (dependency/'src').mkdir(parents=True)
            (dependency/'Cargo.toml').write_text('dependency metadata')
            (dependency/'src/lib.rs').write_text('dependency source')
            with patch.object(gate,'ROOT',root), patch.object(gate,'time_dependency',return_value={
                'version':'0.1.18','manifest_path':str(dependency/'Cargo.toml'),'package_checksum':'a'*64}):
                inventory = {key.replace('\\','/'):value for key,value in gate.source_manifest().items()}
            self.assertNotIn('docs/reference/__pycache__/capture.cpython-311.pyc',inventory)
            for name in ['capture.bin','capture.log']:
                self.assertEqual(inventory['docs/reference/'+name],gate.digest(root/'docs/reference'/name))
