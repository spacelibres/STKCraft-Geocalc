"""Live NASA WGC comparisons. Never infer parity from unavailable or unmapped output."""
import json
import os
import sys
import urllib.error
from decimal import Decimal
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import wgc2_geometry_compare as wgc

DEFAULT = [{'name': 'NASA NAIF WGC2', 'url': 'https://wgc2.jpl.nasa.gov:8443/webgeocalc/api', 'kernel_sets': [1]}]

def validate_url(url):
    parsed = urlsplit(url)
    host = (parsed.hostname or '').lower()
    if parsed.scheme != 'https' or not (host == 'nasa.gov' or host.endswith('.nasa.gov')) or parsed.username or parsed.password or parsed.query or parsed.fragment or not parsed.path.endswith('/api'):
        raise ValueError('NASA endpoints must be HTTPS nasa.gov API URLs without credentials, query, or fragment.')
    return url.rstrip('/')

def endpoints():
    entries = json.loads(os.environ.get('STKCRAFT_WEB_WGC_ENDPOINTS', json.dumps(DEFAULT)))
    if not isinstance(entries, list) or not 1 <= len(entries) <= 3: raise ValueError('Configure one to three NASA endpoints.')
    for entry in entries:
        validate_url(entry['url'])
        if not isinstance(entry.get('name'), str) or not entry['name'].strip(): raise ValueError('NASA endpoint requires a name.')
        if not isinstance(entry.get('kernel_sets'), list) or not entry['kernel_sets'] or any(type(x) is not int or x < 0 for x in entry['kernel_sets']): raise ValueError('NASA kernel_sets must be a nonempty list of IDs.')
    return entries

def body_frame(body):
    names = {301:'MOON', 399:'EARTH', 10:'SUN', 499:'MARS', 602:'ENCELADUS'}
    if body not in names:
        raise NotImplementedError('No verified default frame for this body.')
    return 'IAU_' + names[body]


def sub_method(p):
    method = p.get('method','NEAR_POINT/ELLIPSOID')
    for key in ('Near point: ellipsoid', 'Intercept: ellipsoid'):
        if method.upper().replace(': ', '_').replace('/', '_').replace(' ', '_') == key.upper().replace(': ', '_').replace(' ', '_'):
            return key
    raise NotImplementedError('Unsupported subpoint method.')


def vector(p):
    return dict(directionVectorType='VECTOR_IN_REFERENCE_FRAME',
                directionFrame=p.get('direction_frame',p.get('reference_frame','J2000')),
                directionVectorX=p['x'],directionVectorY=p['y'],directionVectorZ=p['z'])


def payload_for(operation, p, kernel_sets, instrument=None):
    common = {'kernels': [{'type': 'KERNEL_SET', 'id': i} for i in kernel_sets]}
    corr = p.get('correction', 'NONE')
    if operation in ('utc_to_et', 'wgc_gps_seconds_to_et'):
        if operation == 'utc_to_et':
            if int(p['year']) < 1583 or str(p.get('calendar', '')).upper() not in ('', 'GREGORIAN', 'MIXED'):
                raise NotImplementedError('Historical or non-Gregorian calendar mapping is not verified for NASA.')
            second = str(p.get('second', 0)).zfill(2)
            times = [f"{int(p['year']):04d}-{int(p['month']):02d}-{int(p['day']):02d}T{int(p.get('hour', 0)):02d}:{int(p.get('minute', 0)):02d}:{second}"]
            system, format_name = 'UTC', 'CALENDAR'
        else:
            times = [str(p['gps_seconds'])]
            system, format_name = 'GPS', 'SECONDS_PAST_GPS0'
        return {**common, 'calculationType':'TIME_CONVERSION', 'timeSystem':system, 'timeFormat':format_name, 'times':times, 'timeStep':1, 'timeStepUnits':'SECONDS', 'outputTimeSystem':'TDB', 'outputTimeFormat':'SECONDS_PAST_J2000'}
    if operation in ('state_vector', 'angular_separation', 'phase_angle', 'angular_size', 'osculating_elements'):
        result = {**common, **wgc.time_block([p['epoch_et']]), 'calculationType': operation.upper(), 'aberrationCorrection': corr}
        if operation != 'osculating_elements': result['observer'] = str(p['observer'])
        if operation == 'state_vector': result.update(target=str(p['target']), referenceFrame='J2000', stateRepresentation='RECTANGULAR')
        elif operation == 'angular_size':
            result.update(target=str(p['target']), computationMethod=p.get('method','MAX_RADIUS'))
            if result['computationMethod'] == 'LIMB_EXTENTS': result['targetFrame'] = p.get('target_frame', 'IAU_' + str(p['target']))
        elif operation == 'osculating_elements':
            if p.get('gm_source', 'CENTER') != 'CENTER': raise NotImplementedError('Non-default GM source is not mapped to NASA yet.')
            result.update(orbitingBody=str(p['target']), centerBody=str(p['center']), referenceFrame=p.get('reference_frame','J2000'))
        elif operation == 'phase_angle': result.update(target=str(p['target']), illuminator=str(p.get('illuminator', 10)))
        else: result.update(specType='TWO_TARGETS', target1=str(p['target1']), target2=str(p['target2']), shape1=p.get('shape1', 'POINT'), shape2=p.get('shape2', 'POINT'), frame1='J2000', frame2='J2000')
        return result
    if operation in ('frame_transformation','illumination_angles','pointing_direction','sub_solar_point',
                     'sub_observer_point','surface_intercept_point','tangent_point','planetocentric_solar_longitude'):
        result = dict(common, **wgc.time_block([p['epoch_et']]), calculationType=operation.upper())
        if operation == 'pointing_direction':
            if (p.get('direction_type','POSITION'),p.get('magnitude','UNIT'),p.get('representation','RECTANGULAR')) != ('POSITION','PRESERVE_ORIGINAL','RECTANGULAR'):
                raise NotImplementedError('Only preserved rectangular position vectors are verified.')
            return dict(result,direction=dict(directionType='POSITION',observer=str(p['observer']),
                        target=str(p['target']),aberrationCorrection=corr,antiVectorFlag=p.get('anti',False)),
                        referenceFrame=p.get('output_frame','J2000'),coordinateRepresentation='RECTANGULAR',
                        vectorMagnitude='PRESERVE_ORIGINAL')
        result['aberrationCorrection'] = corr
        if operation == 'frame_transformation':
            if corr != 'NONE' or p.get('orientation','MATRIX_ALL_ONE_ROW')!='MATRIX_ALL_ONE_ROW' or p.get('angular_velocity','NOT_INCLUDED')!='NOT_INCLUDED':
                raise NotImplementedError('Only simultaneous single-row rotation matrices are verified.')
            return dict(result,frame1=p['frame1'],frame2=p['frame2'],orientationRepresentation='MATRIX_ALL_ONE_ROW',
                        angularVelocityRepresentation='NOT_INCLUDED')
        if operation == 'planetocentric_solar_longitude':
            return dict(result,body=str(p['target']),targetFrame=body_frame(p['target']))
        result.update(target=str(p['target']),observer=str(p['observer']),
                      targetFrame=p.get('target_frame') or body_frame(p['target']))
        if operation == 'illumination_angles':
            if p.get('illuminator',10)!=10:
                raise NotImplementedError('This mapping requires solar illumination.')
            return dict(result,shape1='ELLIPSOID',coordinateRepresentation='PLANETODETIC',
                        longitude=p['longitude_deg'],latitude=p['latitude_deg'],altitude=p.get('altitude_km',0))
        if operation == 'tangent_point':
            direction = (vector(p) if any(p.get(k,0) for k in 'xyz') else
                         dict(directionVectorType='DIRECTION_TO_OBJECT',directionObject=str(p['target'])))
            return dict(result,**direction,computationMethod='ELLIPSOID',
                        correctionLocus=p.get('correction_locus','TANGENT_POINT'),coordinateRepresentation='PLANETOGRAPHIC')
        result['stateRepresentation']='RECTANGULAR'
        if operation == 'surface_intercept_point':
            return dict(result,**vector(p),shape1='ELLIPSOID')
        return dict(result,subPointType=sub_method(p))
    if operation in FINDERS:
        condition = {'relationalCondition': p.get('relation', '>'), 'referenceValue': p.get('reference', 0)}
        if condition['relationalCondition'] == 'RANGE': condition['upperLimit'] = p['upper']
        result = {**common, 'calculationType': operation.upper(), 'timeSystem': 'TDB', 'timeFormat': 'SECONDS_PAST_J2000', 'intervals': [{'startTime': str(v['start']), 'endTime': str(v['end'])} for v in p['confinement']], 'timeStep': p['step_seconds'], 'timeStepUnits': 'SECONDS', 'outputTimeSystem': 'TDB', 'outputTimeFormat': 'SECONDS_PAST_J2000', 'outputDurationUnits': 'SECONDS', 'shouldComplementWindow': False, 'intervalAdjustment': 'NO_ADJUSTMENT', 'intervalFiltering': 'NO_FILTERING', 'target': str(p.get('target',0)), 'observer': str(p['observer']), 'aberrationCorrection': corr, 'condition': condition}
        # Additional post-processing is not silently discarded.
        if any(p.get(k) not in (None, False, '', 0, 'NONE', 'NO_ADJUSTMENT', 'NO_FILTERING', 'SECONDS') for k in ('complement', 'adjustment', 'interval_adjustment', 'interval_amount', 'filter', 'filter_threshold', 'duration_units')): raise NotImplementedError('This finder post-processing configuration is not mapped to NASA yet.')
        if operation in ('gf_target_in_instrument_fov_search','gf_ray_in_fov_search'):
            if instrument != -82360 or p['observer'] != -82 or kernel_sets != [1]:
                raise NotImplementedError('Verified FOV mapping requires the Cassini ISS NAC context.')
            result.pop('condition')
            result['kernels']=[{'type':'KERNEL_SET','id':5},{'type':'KERNEL','path':'pds/wgc/kernels/spk/de442.bsp'}]
            result.update(instrument='CASSINI_ISS_NAC',observer='CASSINI')
            if operation == 'gf_ray_in_fov_search':
                result.pop('target')
                return dict(result,**vector(p))
            return dict(result,shape=p.get('shape1','POINT'),targetFrame=p.get('target_frame') or body_frame(p['target']))
        if operation == 'gf_occultation_search':
            result.pop('condition')
            result['target1'] = result.pop('target')
            return dict(result,target2=str(p.get('second',10)),
                        shape1=p.get('shape1','ELLIPSOID'),shape2=p.get('shape2','POINT'),
                        frame1=body_frame(p['target']),frame2=body_frame(p.get('second',10)),
                        occultationType=p.get('occultation_type','ANY'))
        if operation in ('gf_sub_point_search','gf_surface_intercept_point_search','gf_illumination_angles_search'):
            result['targetFrame']=p.get('target_frame') or body_frame(p['target'])
            if operation == 'gf_illumination_angles_search':
                condition['angleType']=p.get('angle','PHASE')
                return dict(result,illuminator=str(p.get('illuminator',10)),shape1='ELLIPSOID',
                            coordinateRepresentation='RECTANGULAR',offSurfaceFlag=True,x=p['x'],y=p['y'],z=p['z'])
            condition.update(coordinateSystem=p.get('coordinate_system','RECTANGULAR'),coordinate=p.get('coordinate','X'))
            if operation == 'gf_sub_point_search':
                return dict(result,subPointType=sub_method(p))
            return dict(result,**vector(p))
        if operation == 'gf_phase_angle_search': result['illuminator'] = str(p.get('illuminator', 10))
        if operation == 'gf_coordinate_search':
            result['referenceFrame'] = p.get('reference_frame', 'J2000')
            condition.update(coordinateSystem=p.get('coordinate_system', 'RECTANGULAR'), coordinate=p.get('coordinate', 'X'))
        if operation == 'gf_angular_separation_search':
            result['target1'] = result.pop('target')
            result['target2'] = str(p.get('second',10))
            result['shape1'], result['shape2'] = p.get('shape1','POINT'), p.get('shape2','POINT')
        return result
    raise NotImplementedError('A verified NASA request mapping is not yet available for this operation.')

MAPS = {'angular_size': {'DATE':'epoch_et','ANGULAR_SIZE':'angular_size_deg','MIN_ANGULAR_SIZE':'min_angular_size_deg','MAX_ANGULAR_SIZE':'max_angular_size_deg'}, 'osculating_elements': {'DATE':'epoch_et','PERIFOCAL_DISTANCE':'perifocal_distance_km','ECCENTRICITY':'eccentricity','INCLINATION':'inclination_deg','ASCENDING_NODE_LONGITUDE':'ascending_node_deg','ARGUMENT_OF_PERIAPSE':'argument_of_periapsis_deg','MEAN_ANOMALY_AT_EPOCH':'mean_anomaly_deg','ORBITING_BODY_RANGE':'range_km','ORBITING_BODY_SPEED':'speed_km_s','PERIOD':'period_s','CENTER_BODY_GM':'gm_km3_s2','TRUE_ANOMALY':'true_anomaly_deg','SEMIMAJOR_AXIS':'semi_major_axis_km'}, 'utc_to_et': {'DATE2':'et'}, 'wgc_gps_seconds_to_et': {'DATE2':'et'}, 'state_vector': {'DATE':'epoch_et','DISTANCE':'range_km','SPEED':'speed_km_s','X':'x_km','Y':'y_km','Z':'z_km','D_X_DT':'vx_km_s','D_Y_DT':'vy_km_s','D_Z_DT':'vz_km_s','TIME_AT_TARGET':'time_at_target_et','LIGHT_TIME':'light_time_s'}, 'angular_separation': {'DATE':'epoch_et','ANGULAR_SEPARATION':'separation_deg'}, 'phase_angle': {'DATE':'epoch_et','PHASE_ANGLE':'phase_deg'}}

# Ordered metadata from retained WGC results. DATE occurs twice in finder output.
SCHEMAS = {'state_vector': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                  ('DISTANCE', 'NUMBER', 'km', 'Distance (km)'),
                  ('SPEED', 'NUMBER', 'km/s', 'Speed (km/s)'),
                  ('X', 'NUMBER', 'km', 'X (km)'),
                  ('Y', 'NUMBER', 'km', 'Y (km)'),
                  ('Z', 'NUMBER', 'km', 'Z (km)'),
                  ('D_X_DT', 'NUMBER', 'km/s', 'dX/dt (km/s)'),
                  ('D_Y_DT', 'NUMBER', 'km/s', 'dY/dt (km/s)'),
                  ('D_Z_DT', 'NUMBER', 'km/s', 'dZ/dt (km/s)'),
                  ('TIME_AT_TARGET', 'DATE', '', 'Time at Target'),
                  ('LIGHT_TIME', 'NUMBER', 's', 'Light Time (s)')],
 'angular_size': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                  ('ANGULAR_SIZE', 'NUMBER', 'deg', 'Angular Size (deg)')],
 'limb': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
          ('MIN_ANGULAR_SIZE', 'NUMBER', 'deg', 'Minimum Angular Size (deg)'),
          ('MAX_ANGULAR_SIZE', 'NUMBER', 'deg', 'Maximum Angular Size (deg)')],
 'angular_separation': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                        ('ANGULAR_SEPARATION', 'NUMBER', 'deg', 'Angular Separation (deg)')],
 'phase_angle': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                 ('PHASE_ANGLE', 'NUMBER', 'deg', 'Phase Angle (deg)')],
 'osculating_elements': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                         ('PERIFOCAL_DISTANCE', 'NUMBER', 'km', 'Perifocal distance (km)'),
                         ('ECCENTRICITY', 'NUMBER', '', 'Eccentricity'),
                         ('INCLINATION', 'NUMBER', 'deg', 'Inclination (deg)'),
                         ('ASCENDING_NODE_LONGITUDE', 'NUMBER', 'deg', 'Ascending node longitude (deg)'),
                         ('ARGUMENT_OF_PERIAPSE', 'NUMBER', 'deg', 'Argument of periapse (deg)'),
                         ('MEAN_ANOMALY_AT_EPOCH', 'NUMBER', 'deg', 'Mean anomaly (deg)'),
                         ('ORBITING_BODY_RANGE', 'NUMBER', 'km', 'Orbiting body range (km)'),
                         ('ORBITING_BODY_SPEED', 'NUMBER', 'km/s', 'Orbiting body speed (km/s)'),
                         ('PERIOD', 'NUMBER', 's', 'Period (s)'),
                         ('CENTER_BODY_GM', 'NUMBER', 'km^3/s^2', 'Central Body GM (km^3/s^2)'),
                         ('TRUE_ANOMALY', 'NUMBER', 'deg', 'True anomaly (deg)'),
                         ('SEMIMAJOR_AXIS', 'NUMBER', 'km', 'Semi-major axis (km)')],
 'finder': [('DATE', 'DATE', '', 'Start Time'),
            ('DATE', 'DATE', '', 'Stop Time'),
            ('DURATION', 'NUMBER', 's', 'Duration (secs)')]}

SCHEMAS.update({'frame_transformation': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                          ('M11', 'NUMBER', '', 'M11'),
                          ('M12', 'NUMBER', '', 'M12'),
                          ('M13', 'NUMBER', '', 'M13'),
                          ('M21', 'NUMBER', '', 'M21'),
                          ('M22', 'NUMBER', '', 'M22'),
                          ('M23', 'NUMBER', '', 'M23'),
                          ('M31', 'NUMBER', '', 'M31'),
                          ('M32', 'NUMBER', '', 'M32'),
                          ('M33', 'NUMBER', '', 'M33')],
 'illumination_angles': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                         ('INCIDENCE_ANGLE', 'NUMBER', 'deg', 'Incidence Angle (deg)'),
                         ('EMISSION_ANGLE', 'NUMBER', 'deg', 'Emission Angle (deg)'),
                         ('PHASE_ANGLE', 'NUMBER', 'deg', 'Phase Angle (deg)'),
                         ('OBSERVER_ALTITUDE', 'NUMBER', 'km', 'Observer Distance (km)'),
                         ('TIME_AT_POINT', 'DATE', '', 'Time at Point'),
                         ('LIGHT_TIME', 'NUMBER', 's', 'Light Time (s)'),
                         ('LTST', 'STRING', '', 'Local True Solar Time')],
 'pointing_direction': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                        ('X', 'NUMBER', 'km', 'X (km)'),
                        ('Y', 'NUMBER', 'km', 'Y (km)'),
                        ('Z', 'NUMBER', 'km', 'Z (km)')],
 'sub_solar_point': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                     ('X', 'NUMBER', 'km', 'X (km)'),
                     ('Y', 'NUMBER', 'km', 'Y (km)'),
                     ('Z', 'NUMBER', 'km', 'Z (km)'),
                     ('SUB_POINT_RADIUS', 'NUMBER', 'km', 'Sub-Point Radius (km)'),
                     ('OBSERVER_ALTITUDE', 'NUMBER', 'km', 'Observer Distance (km)'),
                     ('INCIDENCE_ANGLE', 'NUMBER', 'deg', 'Incidence Angle (deg)'),
                     ('EMISSION_ANGLE', 'NUMBER', 'deg', 'Emission Angle (deg)'),
                     ('PHASE_ANGLE', 'NUMBER', 'deg', 'Phase Angle (deg)'),
                     ('TIME_AT_POINT', 'DATE', '', 'Time at Point'),
                     ('LIGHT_TIME', 'NUMBER', 's', 'Light Time (s)')],
 'sub_observer_point': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                        ('X', 'NUMBER', 'km', 'X (km)'),
                        ('Y', 'NUMBER', 'km', 'Y (km)'),
                        ('Z', 'NUMBER', 'km', 'Z (km)'),
                        ('SUB_POINT_RADIUS', 'NUMBER', 'km', 'Sub-Point Radius (km)'),
                        ('OBSERVER_ALTITUDE', 'NUMBER', 'km', 'Observer Distance (km)'),
                        ('INCIDENCE_ANGLE', 'NUMBER', 'deg', 'Incidence Angle (deg)'),
                        ('EMISSION_ANGLE', 'NUMBER', 'deg', 'Emission Angle (deg)'),
                        ('PHASE_ANGLE', 'NUMBER', 'deg', 'Phase Angle (deg)'),
                        ('TIME_AT_POINT', 'DATE', '', 'Time at Point'),
                        ('LIGHT_TIME', 'NUMBER', 's', 'Light Time (s)'),
                        ('LTST', 'STRING', '', 'Local True Solar Time')],
 'surface_intercept_point': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                             ('X', 'NUMBER', 'km', 'X (km)'),
                             ('Y', 'NUMBER', 'km', 'Y (km)'),
                             ('Z', 'NUMBER', 'km', 'Z (km)'),
                             ('INTERCEPT_RADIUS', 'NUMBER', 'km', 'Intercept Radius (km)'),
                             ('OBSERVER_ALTITUDE', 'NUMBER', 'km', 'Observer Distance (km)'),
                             ('INCIDENCE_ANGLE', 'NUMBER', 'deg', 'Incidence Angle (deg)'),
                             ('EMISSION_ANGLE', 'NUMBER', 'deg', 'Emission Angle (deg)'),
                             ('PHASE_ANGLE', 'NUMBER', 'deg', 'Phase Angle (deg)'),
                             ('TIME_AT_POINT', 'DATE', '', 'Time at Point'),
                             ('LIGHT_TIME', 'NUMBER', 's', 'Light Time (s)'),
                             ('LTST', 'STRING', '', 'Local True Solar Time')],
 'tangent_point': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                   ('TANGENT_POINT_GEOMETRY', 'STRING', '', 'Tangent Point Geometry'),
                   ('TANGENT_POINT_LONGITUDE', 'NUMBER', 'deg', 'Tangent Point Longitude (deg)'),
                   ('TANGENT_POINT_LATITUDE', 'NUMBER', 'deg', 'Tangent Point Latitude (deg)'),
                   ('TANGENT_POINT_ALTITUDE', 'NUMBER', 'km', 'Tangent Point Altitude (km)'),
                   ('SURFACE_POINT_LONGITUDE', 'NUMBER', 'deg', 'Surface Point Longitude (deg)'),
                   ('SURFACE_POINT_LATITUDE', 'NUMBER', 'deg', 'Surface Point Latitude (deg)'),
                   ('SURFACE_POINT_ALTITUDE', 'NUMBER', 'km', 'Surface Point Altitude (km)'),
                   ('DISTANCE_TO_TANGENT_POINT', 'NUMBER', 'km', 'Distance to Tangent Point (km)'),
                   ('INCIDENCE_ANGLE', 'NUMBER', 'deg', 'Incidence Angle (deg)'),
                   ('EMISSION_ANGLE', 'NUMBER', 'deg', 'Emission Angle (deg)'),
                   ('PHASE_ANGLE', 'NUMBER', 'deg', 'Phase Angle (deg)'),
                   ('TIME_AT_POINT', 'DATE', '', 'Time at Point'),
                   ('LIGHT_TIME', 'NUMBER', 's', 'Light Time (s)'),
                   ('LTST', 'STRING', '', 'Local True Solar Time')],
 'planetocentric_solar_longitude': [('DATE', 'NUMBER', '', 'TDB seconds past J2000'),
                                    ('PLANETOCENTRIC_SOLAR_LONGITUDE', 'NUMBER', 'deg', 'Planetocentric L_s (deg)')]})

SURFACE_FIELDS = dict(DATE='epoch_et', INCIDENCE_ANGLE='incidence_deg',
    EMISSION_ANGLE='emission_deg', PHASE_ANGLE='phase_deg', OBSERVER_ALTITUDE='range_km',
    TIME_AT_POINT='surface_epoch_et', LIGHT_TIME='light_time_s', LTST='local_solar_time',
    X='x_km', Y='y_km', Z='z_km', SUB_POINT_RADIUS='radius_km', INTERCEPT_RADIUS='radius_km')
for operation in ('illumination_angles','sub_observer_point','sub_solar_point','surface_intercept_point'):
    MAPS[operation] = SURFACE_FIELDS
MAPS['tangent_point'] = dict(SURFACE_FIELDS, TANGENT_POINT_GEOMETRY='geometry',
    TANGENT_POINT_LONGITUDE='tangent_longitude_deg', TANGENT_POINT_LATITUDE='tangent_latitude_deg',
    TANGENT_POINT_ALTITUDE='tangent_altitude_km', SURFACE_POINT_LONGITUDE='surface_longitude_deg',
    SURFACE_POINT_LATITUDE='surface_latitude_deg', SURFACE_POINT_ALTITUDE='surface_altitude_pgr_km',
    DISTANCE_TO_TANGENT_POINT='range_km')
MAPS['planetocentric_solar_longitude'] = dict(DATE='epoch_et', PLANETOCENTRIC_SOLAR_LONGITUDE='longitude_deg')
MAPS['pointing_direction'] = dict(DATE='epoch_et', X='value1', Y='value2', Z='value3')
MAPS['frame_transformation'] = {c[0]:c[0] for c in SCHEMAS['frame_transformation']}

FINDERS = frozenset(('gf_distance_search', 'gf_range_rate_search', 'gf_phase_angle_search',
                     'gf_coordinate_search', 'gf_angular_separation_search',
                     'gf_sub_point_search', 'gf_illumination_angles_search', 'gf_surface_intercept_point_search',
                     'gf_occultation_search', 'gf_target_in_instrument_fov_search', 'gf_ray_in_fov_search'))


def mismatch(reason):
    return {'status':'schema_mismatch', 'message':reason, 'cells':[], 'unmapped':[]}


def compare(operation, local, remote, parameters=None):
    if not isinstance(local, dict) or not isinstance(remote, dict):
        return mismatch('Expected two result tables.')
    columns, rows = remote.get('columns'), remote.get('rows')
    own_columns, own_rows = local.get('columns'), local.get('rows')
    if not all(isinstance(v, list) for v in (columns, rows, own_columns, own_rows)):
        return mismatch('Explicit columns and rows are required.')
    if (not all(isinstance(c, dict) for c in columns)
            or not all(isinstance(c, str) and c for c in own_columns)
            or len(set(own_columns)) != len(own_columns)):
        return mismatch('Malformed column metadata or duplicate local fields.')
    for fields, data in ((columns, rows), (own_columns, own_rows)):
        if any(not isinstance(row, list) or len(row) != len(fields) for row in data):
            return mismatch('Invalid result row width.')
    finder = operation in FINDERS
    schema = 'finder' if finder else operation
    if operation == 'angular_size':
        limb = ('min_angular_size_deg' in own_columns if parameters is None
                else parameters.get('method') == 'LIMB_EXTENTS')
        if limb:
            schema = 'limb'
    if operation in ('finder', 'limb'):
        return mismatch('Unknown operation.')
    if schema in SCHEMAS:
        actual = [tuple(c.get(k) for k in ('outputID','type','units','name')) for c in columns]
        if actual != SCHEMAS[schema]:
            return mismatch('Unexpected NASA fields, order, types, names or units.')
        if finder:
            if own_columns != ['start_et','end_et','duration']:
                return mismatch('Expected ordered local start, stop and duration.')
        elif any(MAPS[operation][c['outputID']] not in own_columns for c in columns):
            return mismatch('Required local measurement missing.')
    elif operation not in ('utc_to_et','wgc_gps_seconds_to_et'):
        return mismatch('No verified result schema.')
    if len(rows) != len(own_rows):
        return {'status':'difference', 'message':f'Row count differs: local {len(own_rows)}, NASA {len(rows)}.', 'cells':[], 'unmapped':[]}
    if not finder and len(rows) != 1:
        return mismatch('A single-epoch request requires one row.')
    if finder and not rows:
        return {'status':'empty_match','message':'Both validated tables contain no intervals. No numeric cells were compared.', 'cells':[], 'unmapped':[]}
    cells, unmapped = [], []
    for row_index, (own, reference) in enumerate(zip(own_rows, rows)):
        for i, col in enumerate(columns):
            output_id = col.get('outputID', '')
            local_name = (['start_et', 'end_et', 'duration'][i] if finder else MAPS.get(operation, {}).get(output_id))
            if not local_name or local_name not in own_columns:
                if output_id not in unmapped: unmapped.append(output_id or f'column {i + 1}')
                continue
            local_value = own[own_columns.index(local_name)]
            if schema in SCHEMAS and col['type'] == 'STRING':
                if not all(isinstance(v,str) and v.strip() for v in (local_value,reference[i])):
                    return mismatch('Invalid text output.')
                cells.append(dict(row=row_index+1,field=col['name'],local=local_value,formatted=local_value,
                                  nasa=reference[i],difference='',equal=local_value==reference[i]))
                continue
            if schema in SCHEMAS:
                numeric = (float, int, Decimal)
                expected = str if col['type'] == 'DATE' else numeric
                if (isinstance(reference[i], bool) or not isinstance(reference[i], expected)
                        or isinstance(local_value, bool) or not isinstance(local_value, numeric)):
                    return mismatch('Invalid measurement type.')
            try:
                local_formatted = wgc.wgc_output_value(local_value, output_id)
                nasa_value = wgc.finite_decimal(reference[i], 'NASA output')
                equal = local_formatted == nasa_value
                delta = str(local_formatted - nasa_value)
            except (ValueError, TypeError, RuntimeError):
                if schema in SCHEMAS:
                    return mismatch('Invalid or non-finite measurement.')
                if output_id not in unmapped: unmapped.append(output_id or f'column {i + 1}')
                continue
            cells.append({'row': row_index + 1, 'field': col.get('name', output_id), 'local': str(local_value), 'formatted': str(local_formatted), 'nasa': str(reference[i]), 'difference': delta, 'equal': equal})
    status = 'difference' if any(not cell['equal'] for cell in cells) else 'partial' if unmapped or not cells or schema not in SCHEMAS else 'display_match'
    return {'status':status, 'cells':cells, 'unmapped':unmapped, 'message':'Equality compares NASA displayed values after verified WGC serialization; it does not establish binary equality or identical kernels.'}

def main(request):
    attempts = []
    for entry in endpoints():
        try:
            payload = payload_for(request['operation'], request['parameters'], entry['kernel_sets'],request.get('instrument'))
        except NotImplementedError as error:
            return {'status':'unsupported','message':str(error),'attempts':attempts}
        entry = dict(entry,kernel_sets=[k['id'] for k in payload['kernels'] if k['type']=='KERNEL_SET'])
        wgc.API_BASE = validate_url(entry['url'])
        try:
            remote = wgc.Wgc(False, 25).run(payload)
            if remote.get('status') != 'OK': return {'status':'error','message':str(remote.get('message','NASA calculation failed')), 'endpoint':entry['name'], 'url':entry['url'], 'kernel_sets':entry['kernel_sets'], 'attempts':attempts}
            comparison = compare(request['operation'], request['local'], remote, request['parameters'])
            return {**comparison, 'endpoint':entry['name'], 'url':entry['url'], 'kernel_sets':entry['kernel_sets'], 'calculation_id':remote.get('calculationId'), 'attempts':attempts}
        except urllib.error.HTTPError as error:
            if error.code < 500: return {'status':'error','message':f'NASA HTTP {error.code}', 'endpoint':entry['name'], 'url':entry['url'], 'kernel_sets':entry['kernel_sets'], 'attempts':attempts}
            attempts.append({'endpoint':entry['name'], 'error':f'HTTP {error.code}'})
        except (urllib.error.URLError, TimeoutError, OSError) as error:
            attempts.append({'endpoint':entry['name'], 'error':str(error)})
        except RuntimeError as error:
            return {'status':'error','message':str(error), 'endpoint':entry['name'], 'url':entry['url'], 'kernel_sets':entry['kernel_sets'], 'attempts':attempts}
    return {'status':'unavailable','message':'All configured NASA endpoints failed to respond.', 'attempts':attempts}

if __name__ == '__main__':
    try: print(json.dumps(main(json.load(sys.stdin)), default=str, allow_nan=False))
    except Exception as error: print(json.dumps({'status':'error','message':str(error)}))
