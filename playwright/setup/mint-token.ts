// Mints admin-plane JWTs the same way core's JwtService::generate_admin_token
// does, signing with the server's own signing key. The algorithm follows the
// key type, as the server's keyring binds it: EdDSA for an Ed25519 key, RS256
// for an RSA key; a header naming any other algorithm is refused. Roles inside the token
// are IGNORED by the server — users.roles in the database decides per request —
// so one claim shape serves every principal; only `sub`/`email` vary.
import { createPrivateKey, createPublicKey, randomUUID } from 'node:crypto';
import { SignJWT, importPKCS8 } from 'jose';

export interface MintParams {
  userId: string;
  email: string;
  issuer: string;
  kid: string;
  signingPem: string;
  /** Must name a `user_sessions` row belonging to `userId` — the server
   *  attests this and replaces an unattested cookie with an anonymous one. */
  sessionId: string;
  ttlSeconds?: number;
}

export interface PublicJwk {
  kid: string;
  kty?: string;
  n?: string;
  e?: string;
  x?: string;
}

function algorithmOf(signingPem: string): 'EdDSA' | 'RS256' {
  const type = createPrivateKey(signingPem).asymmetricKeyType;
  if (type === 'ed25519') return 'EdDSA';
  if (type === 'rsa') return 'RS256';
  throw new Error(`signing key type ${type} signs no algorithm the server verifies`);
}

// The kid of the JWKS entry whose public key is the signing key's own, so a
// staged or retired key listed beside it is never named in the header.
export function kidOf(keys: PublicJwk[], signingPem: string): string {
  const own = createPublicKey(createPrivateKey(signingPem)).export({ format: 'jwk' }) as PublicJwk;
  const match = keys.find((k) =>
    own.kty === 'OKP' ? k.kty === 'OKP' && k.x === own.x : k.kty === 'RSA' && k.n === own.n && k.e === own.e,
  );
  if (!match) throw new Error('the signing key is not published in /.well-known/jwks.json');
  return match.kid;
}

export async function mintToken(p: MintParams): Promise<string> {
  const alg = algorithmOf(p.signingPem);
  // signing_key.pem may be PKCS#1 ("BEGIN RSA PRIVATE KEY"); jose only imports
  // PKCS#8, so normalize through node:crypto first.
  const pkcs8 = createPrivateKey(p.signingPem).export({ type: 'pkcs8', format: 'pem' }).toString();
  const key = await importPKCS8(pkcs8, alg);

  const now = Math.floor(Date.now() / 1000);
  const ttl = p.ttlSeconds ?? 2 * 60 * 60;

  return new SignJWT({
    nbf: now,
    aud: ['web', 'api', 'a2a', 'mcp'],
    jti: randomUUID(),
    scope: 'admin',
    username: p.email,
    email: p.email,
    user_type: 'admin',
    roles: ['admin', 'user'],
    token_type: 'Bearer',
    auth_time: now,
    session_id: p.sessionId,
    rate_limit_tier: 'admin',
  })
    .setProtectedHeader({ alg, kid: p.kid })
    .setSubject(p.userId)
    .setIssuedAt(now)
    .setExpirationTime(now + ttl)
    .setIssuer(p.issuer)
    .sign(key);
}
