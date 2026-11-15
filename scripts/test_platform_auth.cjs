const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const {test} = require('node:test');
const source = fs.readFileSync('heavenlyBound/dist/platform-auth.js','utf8');
assert.equal(source, fs.readFileSync('dashboard/platform-auth.js','utf8'));
function client(config, handler) {
  const events = [], calls = [];
  const handlers={};
  const window = {dispatchEvent:e => {events.push(e.detail); for(const handler of handlers[e.type] || []) handler(e);},addEventListener:(type,handler)=>(handlers[type]??=[]).push(handler)};
  window.parent=window;
  const google = {accounts:{id:{initialize:options => google.options=options,prompt(){},renderButton(){google.rendered=true;}}}};
  window.google = google;
  const document={referrer:'',getElementById:()=>window.peerFrame,createElement:()=>({style:{},append(){},showModal(){},close(){},remove(){}}),body:{append(){}}};
  vm.runInNewContext(source, {window, google, location:{hostname:'localhost'}, URL, TextEncoder,
    CustomEvent:class {constructor(type,opts){this.type=type;this.detail=opts.detail;}},setInterval(){},
    document, fetch:async (url,options) => {
      calls.push({url,options});
      return {ok:true,status:200,json:async()=>url==='auth-config.json'?config:handler(url,options)};
    }});
  return {auth:window.PlatformAuth,window,google,events,calls,handlers,document};
}
const flush = () => new Promise(resolve=>setImmediate(resolve));
test('unconfigured and insecure deployments cannot claim sign-in', async()=>{
  for(const config of [{},{apiOrigin:'http://remote.example',googleClientId:'client'}]) {
    const c = client(config,()=>assert.fail('API must not be reached'));
    await c.auth.signIn();
    assert.ok(c.events.at(-1).error);
    assert.equal(c.events.at(-1).profile,null);
    assert.equal(c.calls.length,1);
  }
});
test('verified session authorizes exact wallet challenge, and logout clears it', async()=>{
  const key = new Uint8Array(32).fill(1), keyHex = '01'.repeat(32);
  let signedMessage='', linked=false, logout=false;
  const c = client({apiOrigin:'https://accounts.example',googleClientId:'client'},(url,options)=>{
    const body=options.body?JSON.parse(options.body):null;
    if(url.endsWith('/oidc')){
      assert.equal(body.id_token,'provider-token');
      assert.equal(options.headers.Authorization,undefined);
      return {session_token:'ab'.repeat(32),expires_at_s:Date.now()/1000+100,did:'did:atlantis:alice',linked_solana_wallet:null};
    }
    assert.equal(options.headers.Authorization,'Bearer '+'ab'.repeat(32));
    assert.equal(options.credentials,'omit');
    if(url.endsWith('/wallet-challenge')){
      assert.equal(body.principal_did,'did:atlantis:alice');assert.equal(body.wallet_pubkey_hex,keyHex);
      return {principal_did:body.principal_did,wallet_pubkey_hex:keyHex,nonce:'nonce',expires_at_s:200};
    }
    if(url.endsWith('/link-wallet')) {linked=true;assert.equal(body.signature_hex,'02'.repeat(64));return {};}
    if(url.endsWith('/me'))return {principal_did:'did:atlantis:alice',linked_solana_wallet:keyHex};
    if(url.endsWith('/logout')){logout=true;return {};}
    assert.fail(url);
  });
  await c.auth.signIn();
  assert.equal(c.google.options.use_fedcm_for_button,true);
  assert.equal(c.google.rendered,true);
  c.google.options.callback({credential:'provider-token'});await flush();
  assert.equal(c.events.at(-1).profile.did,'did:atlantis:alice');
  c.window.solana={connect:async()=>({publicKey:{toBytes:()=>key}}),signMessage:async bytes=>{
    signedMessage=new TextDecoder().decode(bytes);return {signature:new Uint8Array(64).fill(2)};
  }};
  await c.auth.linkWallet();
  assert.ok(linked);
  assert.equal(signedMessage,`KUROSHIO_GYRE_WALLET_LINK_V1\ndid:did:atlantis:alice\nwallet:${keyHex}\nnonce:nonce\nexpires:200`);
  assert.ok(c.events.at(-1).profile.wallet);
  await c.auth.signOut();assert.ok(logout);assert.equal(c.events.at(-1).profile,null);
});

test('portal sign-in opens Lite and old game links use the current release',()=>{
  let destination;
  const elements = Object.fromEntries(['google-login-btn','signout-btn','signed-in-view','signed-out-view'].map(id=>[id,{style:{},addEventListener(type,handler){this.click=handler;}}]));
  const links=[{href:'/game.html'}];
  vm.runInNewContext(fs.readFileSync('theater/portal-auth.js','utf8'),{
    document:{addEventListener(type,handler){handler();},getElementById:id=>elements[id],querySelectorAll:()=>links},
    window:{location:{assign:url=>destination=url}}
  });
  elements['google-login-btn'].click();
  assert.equal(destination,'https://heavenlybound-lite.pages.dev/?signin=google');
  assert.equal(links[0].href,'https://play.tr7n7t7.com/?venue=atlantis');
});
test('Lite handles the portal sign-in intent inside the destination app',()=>{
  const html=fs.readFileSync('dashboard/index.html','utf8');
  const script=[...html.matchAll(/<script(?:\s[^>]*)?>([\s\S]*?)<\/script>/g)].map(match=>match[1]).find(code=>code.includes('let dashIdentity'));
  let requested, cleaned;
  const element={textContent:'',closest:()=>({setAttribute(){}})};
  vm.runInNewContext(script,{
    window:{addEventListener(){}},document:{getElementById:()=>element,querySelector:()=>element,addEventListener(type,handler){handler();}},
    location:{search:'?signin=google',pathname:'/',hash:''},history:{replaceState:(state,title,url)=>cleaned=url},
    URLSearchParams,PlatformAuth:{signIn:provider=>requested=provider}
  });
  assert.equal(requested,'google');
  assert.equal(cleaned,'/');
});

test('embedded account sharing requires a trusted frame and revalidates the bearer with the API',async()=>{
  const peer={};
  const c=client({apiOrigin:'https://accounts.example',googleClientId:'client'},(url,options)=>{
    assert.ok(url.endsWith('/api/auth/me'));
    assert.equal(options.headers.Authorization,'Bearer '+'ef'.repeat(32));
    return {principal_did:'did:atlantis:server-verified',linked_solana_wallet:null};
  });
  c.window.peerFrame={contentWindow:peer};
  const message={source:peer,origin:'https://heavenlybound-lite.pages.dev',data:{type:'kuroshio-auth-session',token:'ef'.repeat(32),expires:Date.now()/1000+300,profile:{did:'untrusted-claim'}}};
  await c.handlers.message[0]({...message,origin:'https://attacker.example'});
  await c.handlers.message[0]({...message,source:{}});
  assert.equal(c.calls.length,0);
  await c.handlers.message[0](message);
  assert.equal(c.events.at(-1).profile.did,'did:atlantis:server-verified');
  let sent;
  const target={postMessage:(data,origin)=>sent={data,origin}};
  assert.equal(c.auth.shareSession(target,'https://attacker.example'),false);
  assert.equal(sent,undefined);
  assert.equal(c.auth.shareSession(target,message.origin),true);
  assert.equal(sent.data.type,'kuroshio-auth-session');
  assert.equal(sent.origin,message.origin);
});
