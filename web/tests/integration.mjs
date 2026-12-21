import test from 'node:test';
import assert from 'node:assert/strict';
const base=process.env.STKCRAFT_WEB_TEST_URL || 'http://127.0.0.1:3100';
async function get(path){const response=await fetch(base+path);assert.equal(response.status,200);return response.json();}
async function post(path,body){const response=await fetch(base+path,{method:'POST',headers:{'content-type':'application/json'},body:JSON.stringify(body)});return {status:response.status,body:await response.json()};}
test('catalog has 24 geometry and finder tools and the qualified Time tool set',async()=>{const data=await get('/api/catalog');assert.equal(data.tools.length,24);assert.equal(new Set(data.tools.map(tool=>tool.name)).size,24);assert.equal(data.tools.filter(tool=>tool.name.startsWith('gf_')).length,11);
 const expected = [
  'lsk_info','delta_at','utc_to_tai','tai_to_utc','utc_to_et','et_to_utc',
  'tai_to_tt','tai_to_gps','gps_to_tai','wgc_week_tow_to_et','wgc_gps_seconds_to_et',
  'wgc_et_to_gps_seconds','wgc_gps_seconds_to_week_tow','wgc_format_output',
  'wgc_et_to_calendar','utc_to_ut1','ut1_to_utc','sclk_to_et','et_to_sclk','format_utc','etcal'
 ];
 assert.deepEqual(data.timeTools.map(tool=>tool.name).sort(),expected.sort());
});
test('WGC time output preserves the J2000 origin and type',async()=>{
 const result=await post('/api/time/convert',{operation:'wgc_format_output',
  parameters:{et:0,system:'TDB',format:'SECONDS_PAST_J2000'}});
 assert.equal(result.status,200);
 assert.equal(result.body.value.value,0);
});
test('checked time is handed directly to geometry',async()=>{const time=await post('/api/time',{direction:'utc_to_et',utc:{year:2024,month:1,day:1,hour:0,minute:0,second:0}});assert.equal(time.status,200);assert.equal(time.body.et,757339269.1839061);const state=await post('/api/calculate',{operation:'state_vector',parameters:{target:301,observer:399,epoch_et:time.body.et,correction:'NONE'}});assert.equal(state.status,200);const data=state.body.structuredContent;assert.equal(data.rows.length,1);assert.equal(data.rows[0][2],time.body.et);assert.deepEqual(data.rows[0].slice(4,7),[-367980.8741384295,142721.0235007984,89314.42193262948]);});
test('finder endpoints preserve native window bits',async()=>{const value=await post('/api/calculate',{operation:'gf_distance_search',parameters:{target:301,observer:399,correction:'NONE',confinement:[{start:0,end:2592000}],step_seconds:3600,relation:'<',reference:400000}});assert.equal(value.status,200);assert.deepEqual(value.body.structuredContent.rows,[[651217.8241794102,2370468.738158972,1719250.9139795618]]);});
test('client supplied kernels and unknown operations are rejected',async()=>{assert.equal((await post('/api/calculate',{operation:'state_vector',parameters:{kernels:{spk:['x']}}})).status,400);assert.equal((await post('/api/calculate',{operation:'nonexistent',parameters:{}})).status,400);});
test('oversized requests are rejected',async()=>{assert.equal((await post('/api/calculate',{operation:'state_vector',parameters:{unused:'x'.repeat(70000)}})).status,400);});
test('invalid civil UTC is rejected by the time library',async()=>{const value=await post('/api/time',{direction:'utc_to_et',utc:{year:2024,month:2,day:30,hour:0,minute:0,second:0}});assert.equal(value.status,400);assert.ok(value.body.error);});
test('leap-second labels match native NAIF ET results',async()=>{for(const [utc,expected] of [[{year:2016,month:12,day:31,hour:23,minute:59,second:59},536500867.1839298],[{year:2016,month:12,day:31,hour:23,minute:59,second:60},536500868.1839298],[{year:2017,month:1,day:1,hour:0,minute:0,second:0},536500869.1839298]]){const result=await post('/api/time',{direction:'utc_to_et',utc});assert.equal(result.status,200);assert.equal(result.body.et,expected);}});
test('time tool and timeline use the same checked ET contract',async()=>{const result=await post('/api/time/convert',{operation:'utc_to_et',parameters:{year:2024,month:1,day:1,hour:0,minute:0,second:0}});assert.equal(result.status,200);assert.equal(result.body.value.et,757339269.1839061);const reverse=await post('/api/time/convert',{operation:'et_to_utc',parameters:{et:result.body.value.et}});assert.equal(reverse.status,200);assert.equal(reverse.body.value.utc.year,2024);assert.equal(reverse.body.value.utc.second,0);});
test('time tools reject client kernel paths and require configured EOP',async()=>{assert.equal((await post('/api/time/convert',{operation:'utc_to_et',parameters:{lsk_path:'x'}})).status,400);const result=await post('/api/time/convert',{operation:'utc_to_ut1',parameters:{year:2024,month:1,day:1,hour:0,minute:0,second:0}});assert.equal(result.status,400);assert.match(result.body.error,/STKCRAFT_WEB_EOP/);});
test('GPS and TDB time tools use the existing Time backend',async()=>{const gps=await post('/api/time/convert',{operation:'wgc_gps_seconds_to_et',parameters:{gps_seconds:0}});assert.equal(gps.status,200);assert.equal(gps.body.value.et,-630763148.8159368);const calendar=await post('/api/time/convert',{operation:'wgc_et_to_calendar',parameters:{et:0,system:'TDB',format:'ymd'}});assert.equal(calendar.status,200);assert.equal(calendar.body.value.calendar,'2000-01-01 12:00:00.000000 TDB');});
