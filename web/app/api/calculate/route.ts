import { NextResponse } from 'next/server';
import { kernelConfig, mcp, nasaComparison, readJson, tools } from '../../../lib/server';
export const runtime = 'nodejs';
export async function POST(request: Request) {
  try {
    const body = await readJson(request);
    if (!body || typeof body !== 'object' || Array.isArray(body)) throw new Error('Expected a JSON object.');
    const { operation, parameters } = body as {operation?: unknown; parameters?: unknown};
    if (typeof operation !== 'string' || !parameters || typeof parameters !== 'object' || Array.isArray(parameters) || 'kernels' in parameters) throw new Error('Provide an operation and parameters; kernels are configured by the server.');
    const catalog = await tools();
    if (!catalog.some(tool => tool.name === operation)) throw new Error('Unknown calculation operation.');
    const kernels = kernelConfig();
    if (!process.env.STKCRAFT_WEB_KERNELS_JSON &&
        (operation==='gf_target_in_instrument_fov_search'||operation==='gf_ray_in_fov_search') &&
        (parameters as Record<string,unknown>).observer===-82) {
      const dir='target/kernels/cassini/';
      kernels.spk.unshift(dir+'200128RU_SCPSE_12280_12328.bsp');
      kernels.pck=[dir+'pck00010.tpc',dir+'enceladus_ssd_250728_v2.tpc'];
      kernels.fk=[...(kernels.fk??[]),dir+'cas_v44.tf'];
      kernels.ik=dir+'cas_iss_v10.ti';
      kernels.instrument_id=-82360;
      kernels.ck=[dir+'12289_12294ra.bc'];
      kernels.sclk=[{spacecraft_id:-82,path:dir+'cas00172.tsc'}];
    }
    const result = await mcp('tools/call', {name:operation, arguments:{...parameters, kernels}});
    const comparison = await nasaComparison(operation, parameters, (result as {structuredContent?: unknown}).structuredContent, kernels.instrument_id);
    return NextResponse.json({...result as object, nasaComparison:comparison});
  } catch (error) { return NextResponse.json({error:error instanceof Error ? error.message : 'Calculation failed'}, {status:400}); }
}
