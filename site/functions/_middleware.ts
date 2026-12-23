/** Cloudflare Pages runs this before each request. The logic lives in the kit. */
import { type Assets, respond } from '../kit/agents/negotiate.ts';
import { brand } from '../src/brand.ts';

interface Context {
  request: Request;
  env: { ASSETS: Assets };
  next: () => Promise<Response>;
}

export const onRequest = ({ request, env, next }: Context): Promise<Response> =>
  respond(request, env.ASSETS, next, brand.site);
