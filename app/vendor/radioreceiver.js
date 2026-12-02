/* radioreceiver.js for tallow's /sdr page. Built by tools/radio/build.mjs from
   jtarrio/radioreceiver d1024aec4b65f797f1383258a9496b5119910b82 with @jtarrio/webrtlsdr, @jtarrio/signals and lit,
   plus tools/radio/remote-rtl.ts (the hermes-1 device).
   Radio Receiver, webrtlsdr and signals: Copyright 2013 Google LLC, 2024-2026 Jacobo Tarrio Barreiro,
   licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0);
   modified for tallow (WebUSB device replaced). lit: BSD-3-Clause, notices at the end. */
var kt=globalThis,Bt=kt.ShadowRoot&&(kt.ShadyCSS===void 0||kt.ShadyCSS.nativeShadow)&&"adoptedStyleSheets"in Document.prototype&&"replace"in CSSStyleSheet.prototype,Di=Symbol(),tr=new WeakMap,gt=class{constructor(e,t,i){if(this._$cssResult$=!0,i!==Di)throw Error("CSSResult is not constructable. Use `unsafeCSS` or `css` instead.");this.cssText=e,this.t=t}get styleSheet(){let e=this.o,t=this.t;if(Bt&&e===void 0){let i=t!==void 0&&t.length===1;i&&(e=tr.get(t)),e===void 0&&((this.o=e=new CSSStyleSheet).replaceSync(this.cssText),i&&tr.set(t,e))}return e}toString(){return this.cssText}},ir=r=>new gt(typeof r=="string"?r:r+"",void 0,Di),x=(r,...e)=>{let t=r.length===1?r[0]:e.reduce((i,s,n)=>i+(o=>{if(o._$cssResult$===!0)return o.cssText;if(typeof o=="number")return o;throw Error("Value passed to 'css' function must be a 'css' function result: "+o+". Use 'unsafeCSS' to pass non-literal values, but take care to ensure page security.")})(s)+r[n+1],r[0]);return new gt(t,r,Di)},Pi=(r,e)=>{if(Bt)r.adoptedStyleSheets=e.map(t=>t instanceof CSSStyleSheet?t:t.styleSheet);else for(let t of e){let i=document.createElement("style"),s=kt.litNonce;s!==void 0&&i.setAttribute("nonce",s),i.textContent=t.cssText,r.appendChild(i)}},zt=Bt?r=>r:r=>r instanceof CSSStyleSheet?(e=>{let t="";for(let i of e.cssRules)t+=i.cssText;return ir(t)})(r):r;var{is:zn,defineProperty:In,getOwnPropertyDescriptor:Ln,getOwnPropertyNames:On,getOwnPropertySymbols:Nn,getPrototypeOf:Un}=Object,It=globalThis,sr=It.trustedTypes,Wn=sr?sr.emptyScript:"",Hn=It.reactiveElementPolyfillSupport,bt=(r,e)=>r,wt={toAttribute(r,e){switch(e){case Boolean:r=r?Wn:null;break;case Object:case Array:r=r==null?r:JSON.stringify(r)}return r},fromAttribute(r,e){let t=r;switch(e){case Boolean:t=r!==null;break;case Number:t=r===null?null:Number(r);break;case Object:case Array:try{t=JSON.parse(r)}catch{t=null}}return t}},Lt=(r,e)=>!zn(r,e),rr={attribute:!0,type:String,converter:wt,reflect:!1,hasChanged:Lt};Symbol.metadata??=Symbol("metadata"),It.litPropertyMetadata??=new WeakMap;var Se=class extends HTMLElement{static addInitializer(e){this._$Ei(),(this.l??=[]).push(e)}static get observedAttributes(){return this.finalize(),this._$Eh&&[...this._$Eh.keys()]}static createProperty(e,t=rr){if(t.state&&(t.attribute=!1),this._$Ei(),this.elementProperties.set(e,t),!t.noAccessor){let i=Symbol(),s=this.getPropertyDescriptor(e,i,t);s!==void 0&&In(this.prototype,e,s)}}static getPropertyDescriptor(e,t,i){let{get:s,set:n}=Ln(this.prototype,e)??{get(){return this[t]},set(o){this[t]=o}};return{get(){return s?.call(this)},set(o){let a=s?.call(this);n.call(this,o),this.requestUpdate(e,a,i)},configurable:!0,enumerable:!0}}static getPropertyOptions(e){return this.elementProperties.get(e)??rr}static _$Ei(){if(this.hasOwnProperty(bt("elementProperties")))return;let e=Un(this);e.finalize(),e.l!==void 0&&(this.l=[...e.l]),this.elementProperties=new Map(e.elementProperties)}static finalize(){if(this.hasOwnProperty(bt("finalized")))return;if(this.finalized=!0,this._$Ei(),this.hasOwnProperty(bt("properties"))){let t=this.properties,i=[...On(t),...Nn(t)];for(let s of i)this.createProperty(s,t[s])}let e=this[Symbol.metadata];if(e!==null){let t=litPropertyMetadata.get(e);if(t!==void 0)for(let[i,s]of t)this.elementProperties.set(i,s)}this._$Eh=new Map;for(let[t,i]of this.elementProperties){let s=this._$Eu(t,i);s!==void 0&&this._$Eh.set(s,t)}this.elementStyles=this.finalizeStyles(this.styles)}static finalizeStyles(e){let t=[];if(Array.isArray(e)){let i=new Set(e.flat(1/0).reverse());for(let s of i)t.unshift(zt(s))}else e!==void 0&&t.push(zt(e));return t}static _$Eu(e,t){let i=t.attribute;return i===!1?void 0:typeof i=="string"?i:typeof e=="string"?e.toLowerCase():void 0}constructor(){super(),this._$Ep=void 0,this.isUpdatePending=!1,this.hasUpdated=!1,this._$Em=null,this._$Ev()}_$Ev(){this._$ES=new Promise(e=>this.enableUpdating=e),this._$AL=new Map,this._$E_(),this.requestUpdate(),this.constructor.l?.forEach(e=>e(this))}addController(e){(this._$EO??=new Set).add(e),this.renderRoot!==void 0&&this.isConnected&&e.hostConnected?.()}removeController(e){this._$EO?.delete(e)}_$E_(){let e=new Map,t=this.constructor.elementProperties;for(let i of t.keys())this.hasOwnProperty(i)&&(e.set(i,this[i]),delete this[i]);e.size>0&&(this._$Ep=e)}createRenderRoot(){let e=this.shadowRoot??this.attachShadow(this.constructor.shadowRootOptions);return Pi(e,this.constructor.elementStyles),e}connectedCallback(){this.renderRoot??=this.createRenderRoot(),this.enableUpdating(!0),this._$EO?.forEach(e=>e.hostConnected?.())}enableUpdating(e){}disconnectedCallback(){this._$EO?.forEach(e=>e.hostDisconnected?.())}attributeChangedCallback(e,t,i){this._$AK(e,i)}_$EC(e,t){let i=this.constructor.elementProperties.get(e),s=this.constructor._$Eu(e,i);if(s!==void 0&&i.reflect===!0){let n=(i.converter?.toAttribute!==void 0?i.converter:wt).toAttribute(t,i.type);this._$Em=e,n==null?this.removeAttribute(s):this.setAttribute(s,n),this._$Em=null}}_$AK(e,t){let i=this.constructor,s=i._$Eh.get(e);if(s!==void 0&&this._$Em!==s){let n=i.getPropertyOptions(s),o=typeof n.converter=="function"?{fromAttribute:n.converter}:n.converter?.fromAttribute!==void 0?n.converter:wt;this._$Em=s,this[s]=o.fromAttribute(t,n.type),this._$Em=null}}requestUpdate(e,t,i){if(e!==void 0){if(i??=this.constructor.getPropertyOptions(e),!(i.hasChanged??Lt)(this[e],t))return;this.P(e,t,i)}this.isUpdatePending===!1&&(this._$ES=this._$ET())}P(e,t,i){this._$AL.has(e)||this._$AL.set(e,t),i.reflect===!0&&this._$Em!==e&&(this._$Ej??=new Set).add(e)}async _$ET(){this.isUpdatePending=!0;try{await this._$ES}catch(t){Promise.reject(t)}let e=this.scheduleUpdate();return e!=null&&await e,!this.isUpdatePending}scheduleUpdate(){return this.performUpdate()}performUpdate(){if(!this.isUpdatePending)return;if(!this.hasUpdated){if(this.renderRoot??=this.createRenderRoot(),this._$Ep){for(let[s,n]of this._$Ep)this[s]=n;this._$Ep=void 0}let i=this.constructor.elementProperties;if(i.size>0)for(let[s,n]of i)n.wrapped!==!0||this._$AL.has(s)||this[s]===void 0||this.P(s,this[s],n)}let e=!1,t=this._$AL;try{e=this.shouldUpdate(t),e?(this.willUpdate(t),this._$EO?.forEach(i=>i.hostUpdate?.()),this.update(t)):this._$EU()}catch(i){throw e=!1,this._$EU(),i}e&&this._$AE(t)}willUpdate(e){}_$AE(e){this._$EO?.forEach(t=>t.hostUpdated?.()),this.hasUpdated||(this.hasUpdated=!0,this.firstUpdated(e)),this.updated(e)}_$EU(){this._$AL=new Map,this.isUpdatePending=!1}get updateComplete(){return this.getUpdateComplete()}getUpdateComplete(){return this._$ES}shouldUpdate(e){return!0}update(e){this._$Ej&&=this._$Ej.forEach(t=>this._$EC(t,this[t])),this._$EU()}updated(e){}firstUpdated(e){}};Se.elementStyles=[],Se.shadowRootOptions={mode:"open"},Se[bt("elementProperties")]=new Map,Se[bt("finalized")]=new Map,Hn?.({ReactiveElement:Se}),(It.reactiveElementVersions??=[]).push("2.0.4");var Bi=globalThis,Ot=Bi.trustedTypes,nr=Ot?Ot.createPolicy("lit-html",{createHTML:r=>r}):void 0,dr="$lit$",Ee=`lit$${Math.random().toFixed(9).slice(2)}$`,ur="?"+Ee,jn=`<${ur}>`,Oe=document,vt=()=>Oe.createComment(""),xt=r=>r===null||typeof r!="object"&&typeof r!="function",zi=Array.isArray,Vn=r=>zi(r)||typeof r?.[Symbol.iterator]=="function",qi=`[ 	
\f\r]`,yt=/<(?:(!--|\/[^a-zA-Z])|(\/?[a-zA-Z][^>\s]*)|(\/?$))/g,or=/-->/g,ar=/>/g,Ie=RegExp(`>|${qi}(?:([^\\s"'>=/]+)(${qi}*=${qi}*(?:[^ 	
\f\r"'\`<>=]|("|')|))|$)`,"g"),hr=/'/g,lr=/"/g,pr=/^(?:script|style|textarea|title)$/i,Ii=r=>(e,...t)=>({_$litType$:r,strings:e,values:t}),p=Ii(1),z=Ii(2),Fo=Ii(3),Ne=Symbol.for("lit-noChange"),m=Symbol.for("lit-nothing"),cr=new WeakMap,Le=Oe.createTreeWalker(Oe,129);function fr(r,e){if(!zi(r)||!r.hasOwnProperty("raw"))throw Error("invalid template strings array");return nr!==void 0?nr.createHTML(e):e}var Zn=(r,e)=>{let t=r.length-1,i=[],s,n=e===2?"<svg>":e===3?"<math>":"",o=yt;for(let a=0;a<t;a++){let h=r[a],c,d,u=-1,g=0;for(;g<h.length&&(o.lastIndex=g,d=o.exec(h),d!==null);)g=o.lastIndex,o===yt?d[1]==="!--"?o=or:d[1]!==void 0?o=ar:d[2]!==void 0?(pr.test(d[2])&&(s=RegExp("</"+d[2],"g")),o=Ie):d[3]!==void 0&&(o=Ie):o===Ie?d[0]===">"?(o=s??yt,u=-1):d[1]===void 0?u=-2:(u=o.lastIndex-d[2].length,c=d[1],o=d[3]===void 0?Ie:d[3]==='"'?lr:hr):o===lr||o===hr?o=Ie:o===or||o===ar?o=yt:(o=Ie,s=void 0);let f=o===Ie&&r[a+1].startsWith("/>")?" ":"";n+=o===yt?h+jn:u>=0?(i.push(c),h.slice(0,u)+dr+h.slice(u)+Ee+f):h+Ee+(u===-2?a:f)}return[fr(r,n+(r[t]||"<?>")+(e===2?"</svg>":e===3?"</math>":"")),i]},St=class r{constructor({strings:e,_$litType$:t},i){let s;this.parts=[];let n=0,o=0,a=e.length-1,h=this.parts,[c,d]=Zn(e,t);if(this.el=r.createElement(c,i),Le.currentNode=this.el.content,t===2||t===3){let u=this.el.content.firstChild;u.replaceWith(...u.childNodes)}for(;(s=Le.nextNode())!==null&&h.length<a;){if(s.nodeType===1){if(s.hasAttributes())for(let u of s.getAttributeNames())if(u.endsWith(dr)){let g=d[o++],f=s.getAttribute(u).split(Ee),k=/([.?@])?(.*)/.exec(g);h.push({type:1,index:n,name:k[2],strings:f,ctor:k[1]==="."?Ei:k[1]==="?"?Ti:k[1]==="@"?Ai:Ke}),s.removeAttribute(u)}else u.startsWith(Ee)&&(h.push({type:6,index:n}),s.removeAttribute(u));if(pr.test(s.tagName)){let u=s.textContent.split(Ee),g=u.length-1;if(g>0){s.textContent=Ot?Ot.emptyScript:"";for(let f=0;f<g;f++)s.append(u[f],vt()),Le.nextNode(),h.push({type:2,index:++n});s.append(u[g],vt())}}}else if(s.nodeType===8)if(s.data===ur)h.push({type:2,index:n});else{let u=-1;for(;(u=s.data.indexOf(Ee,u+1))!==-1;)h.push({type:7,index:n}),u+=Ee.length-1}n++}}static createElement(e,t){let i=Oe.createElement("template");return i.innerHTML=e,i}};function Ye(r,e,t=r,i){if(e===Ne)return e;let s=i!==void 0?t._$Co?.[i]:t._$Cl,n=xt(e)?void 0:e._$litDirective$;return s?.constructor!==n&&(s?._$AO?.(!1),n===void 0?s=void 0:(s=new n(r),s._$AT(r,t,i)),i!==void 0?(t._$Co??=[])[i]=s:t._$Cl=s),s!==void 0&&(e=Ye(r,s._$AS(r,e.values),s,i)),e}var _i=class{constructor(e,t){this._$AV=[],this._$AN=void 0,this._$AD=e,this._$AM=t}get parentNode(){return this._$AM.parentNode}get _$AU(){return this._$AM._$AU}u(e){let{el:{content:t},parts:i}=this._$AD,s=(e?.creationScope??Oe).importNode(t,!0);Le.currentNode=s;let n=Le.nextNode(),o=0,a=0,h=i[0];for(;h!==void 0;){if(o===h.index){let c;h.type===2?c=new Mt(n,n.nextSibling,this,e):h.type===1?c=new h.ctor(n,h.name,h.strings,this,e):h.type===6&&(c=new ki(n,this,e)),this._$AV.push(c),h=i[++a]}o!==h?.index&&(n=Le.nextNode(),o++)}return Le.currentNode=Oe,s}p(e){let t=0;for(let i of this._$AV)i!==void 0&&(i.strings!==void 0?(i._$AI(e,i,t),t+=i.strings.length-2):i._$AI(e[t])),t++}},Mt=class r{get _$AU(){return this._$AM?._$AU??this._$Cv}constructor(e,t,i,s){this.type=2,this._$AH=m,this._$AN=void 0,this._$AA=e,this._$AB=t,this._$AM=i,this.options=s,this._$Cv=s?.isConnected??!0}get parentNode(){let e=this._$AA.parentNode,t=this._$AM;return t!==void 0&&e?.nodeType===11&&(e=t.parentNode),e}get startNode(){return this._$AA}get endNode(){return this._$AB}_$AI(e,t=this){e=Ye(this,e,t),xt(e)?e===m||e==null||e===""?(this._$AH!==m&&this._$AR(),this._$AH=m):e!==this._$AH&&e!==Ne&&this._(e):e._$litType$!==void 0?this.$(e):e.nodeType!==void 0?this.T(e):Vn(e)?this.k(e):this._(e)}O(e){return this._$AA.parentNode.insertBefore(e,this._$AB)}T(e){this._$AH!==e&&(this._$AR(),this._$AH=this.O(e))}_(e){this._$AH!==m&&xt(this._$AH)?this._$AA.nextSibling.data=e:this.T(Oe.createTextNode(e)),this._$AH=e}$(e){let{values:t,_$litType$:i}=e,s=typeof i=="number"?this._$AC(e):(i.el===void 0&&(i.el=St.createElement(fr(i.h,i.h[0]),this.options)),i);if(this._$AH?._$AD===s)this._$AH.p(t);else{let n=new _i(s,this),o=n.u(this.options);n.p(t),this.T(o),this._$AH=n}}_$AC(e){let t=cr.get(e.strings);return t===void 0&&cr.set(e.strings,t=new St(e)),t}k(e){zi(this._$AH)||(this._$AH=[],this._$AR());let t=this._$AH,i,s=0;for(let n of e)s===t.length?t.push(i=new r(this.O(vt()),this.O(vt()),this,this.options)):i=t[s],i._$AI(n),s++;s<t.length&&(this._$AR(i&&i._$AB.nextSibling,s),t.length=s)}_$AR(e=this._$AA.nextSibling,t){for(this._$AP?.(!1,!0,t);e&&e!==this._$AB;){let i=e.nextSibling;e.remove(),e=i}}setConnected(e){this._$AM===void 0&&(this._$Cv=e,this._$AP?.(e))}},Ke=class{get tagName(){return this.element.tagName}get _$AU(){return this._$AM._$AU}constructor(e,t,i,s,n){this.type=1,this._$AH=m,this._$AN=void 0,this.element=e,this.name=t,this._$AM=s,this.options=n,i.length>2||i[0]!==""||i[1]!==""?(this._$AH=Array(i.length-1).fill(new String),this.strings=i):this._$AH=m}_$AI(e,t=this,i,s){let n=this.strings,o=!1;if(n===void 0)e=Ye(this,e,t,0),o=!xt(e)||e!==this._$AH&&e!==Ne,o&&(this._$AH=e);else{let a=e,h,c;for(e=n[0],h=0;h<n.length-1;h++)c=Ye(this,a[i+h],t,h),c===Ne&&(c=this._$AH[h]),o||=!xt(c)||c!==this._$AH[h],c===m?e=m:e!==m&&(e+=(c??"")+n[h+1]),this._$AH[h]=c}o&&!s&&this.j(e)}j(e){e===m?this.element.removeAttribute(this.name):this.element.setAttribute(this.name,e??"")}},Ei=class extends Ke{constructor(){super(...arguments),this.type=3}j(e){this.element[this.name]=e===m?void 0:e}},Ti=class extends Ke{constructor(){super(...arguments),this.type=4}j(e){this.element.toggleAttribute(this.name,!!e&&e!==m)}},Ai=class extends Ke{constructor(e,t,i,s,n){super(e,t,i,s,n),this.type=5}_$AI(e,t=this){if((e=Ye(this,e,t,0)??m)===Ne)return;let i=this._$AH,s=e===m&&i!==m||e.capture!==i.capture||e.once!==i.once||e.passive!==i.passive,n=e!==m&&(i===m||s);s&&this.element.removeEventListener(this.name,this,i),n&&this.element.addEventListener(this.name,this,e),this._$AH=e}handleEvent(e){typeof this._$AH=="function"?this._$AH.call(this.options?.host??this.element,e):this._$AH.handleEvent(e)}},ki=class{constructor(e,t,i){this.element=e,this.type=6,this._$AN=void 0,this._$AM=t,this.options=i}get _$AU(){return this._$AM._$AU}_$AI(e){Ye(this,e)}};var Qn=Bi.litHtmlPolyfillSupport;Qn?.(St,Mt),(Bi.litHtmlVersions??=[]).push("3.2.1");var mr=(r,e,t)=>{let i=t?.renderBefore??e,s=i._$litPart$;if(s===void 0){let n=t?.renderBefore??null;i._$litPart$=s=new Mt(e.insertBefore(vt(),n),n,void 0,t??{})}return s._$AI(r),s};var b=class extends Se{constructor(){super(...arguments),this.renderOptions={host:this},this._$Do=void 0}createRenderRoot(){let e=super.createRenderRoot();return this.renderOptions.renderBefore??=e.firstChild,e}update(e){let t=this.render();this.hasUpdated||(this.renderOptions.isConnected=this.isConnected),super.update(e),this._$Do=mr(t,this.renderRoot,this.renderOptions)}connectedCallback(){super.connectedCallback(),this._$Do?.setConnected(!0)}disconnectedCallback(){super.disconnectedCallback(),this._$Do?.setConnected(!1)}render(){return Ne}};b._$litElement$=!0,b.finalized=!0,globalThis.litElementHydrateSupport?.({LitElement:b});var Gn=globalThis.litElementPolyfillSupport;Gn?.({LitElement:b});(globalThis.litElementVersions??=[]).push("4.1.1");var S=r=>(e,t)=>{t!==void 0?t.addInitializer(()=>{customElements.define(r,e)}):customElements.define(r,e)};var Xn={attribute:!0,type:String,converter:wt,reflect:!1,hasChanged:Lt},Yn=(r=Xn,e,t)=>{let{kind:i,metadata:s}=t,n=globalThis.litPropertyMetadata.get(s);if(n===void 0&&globalThis.litPropertyMetadata.set(s,n=new Map),n.set(t.name,r),i==="accessor"){let{name:o}=t;return{set(a){let h=e.get.call(this);e.set.call(this,a),this.requestUpdate(o,h,r)},init(a){return a!==void 0&&this.P(o,void 0,r),a}}}if(i==="setter"){let{name:o}=t;return function(a){let h=this[o];e.call(this,a),this.requestUpdate(o,h,r)}}throw Error("Unsupported decorator location: "+i)};function l(r){return(e,t)=>typeof t=="object"?Yn(r,e,t):((i,s,n)=>{let o=s.hasOwnProperty(n);return s.constructor.createProperty(n,o?{...i,wrapped:!0}:i),o?Object.getOwnPropertyDescriptor(s,n):void 0})(r,e,t)}function w(r){return l({...r,state:!0,attribute:!1})}var Ue=(r,e,t)=>(t.configurable=!0,t.enumerable=!0,Reflect.decorate&&typeof e!="object"&&Object.defineProperty(r,e,t),t);function y(r,e){return(t,i,s)=>{let n=o=>o.renderRoot?.querySelector(r)??null;if(e){let{get:o,set:a}=typeof i=="object"?t:s??(()=>{let h=Symbol();return{get(){return this[h]},set(c){this[h]=c}}})();return Ue(t,i,{get(){let h=o.call(this);return h===void 0&&(h=n(this),(h!==null||this.hasUpdated)&&a.call(this,h)),h}})}return Ue(t,i,{get(){return n(this)}})}}function We(r,e,t){Li.set(r,{demod:e,config:t})}function Je(){return[...Li.keys()]}function Nt(r){let e=Oi(r);return new e.config(r).mode}function gr(r,e,t,i){let s=Oi(t);return new s.demod(r,e,t,i)}function q(r){let e=Oi(r);return new e.config(r)}var se=class{base;constructor(e){this.base=e}get mode(){return typeof this.base=="string"&&(this.base=this.create(this.base)),this.base}set mode(e){this.base=e}hasStereo(){return!1}getStereo(){return!1}setStereo(e){return this}hasBandwidth(){return!1}setBandwidth(e){return this}hasSquelch(){return!1}getSquelch(){return 0}setSquelch(e){return this}},Li=new Map;function Oi(r){let e=typeof r=="string"?r:r.scheme,t=Li.get(e);if(!t)throw`Scheme "${e}" was not registered.`;return t}var Ut=class r{static OUT_RATE=48e3;constructor(e){this.newAudioContext=e?.newAudioContext||(()=>new AudioContext),this.timeBuffer=e?.timeBuffer||.15,this.pool=new Map,this.lastPlayedAt=-1,this.ac=void 0,this.gainNode=void 0,this.gain=0}newAudioContext;timeBuffer;pool=new Map;lastPlayedAt;ac;gainNode;gain;play(e,t){(this.ac===void 0||this.gainNode===void 0)&&(this.ac=this.newAudioContext(),this.gainNode=this.ac.createGain(),this.gainNode.gain.value=this.gain,this.gainNode.connect(this.ac.destination));let i=this.ac.currentTime,s=this.lastPlayedAt+e.length/r.OUT_RATE;this.lastPlayedAt=s>i?s:i+this.timeBuffer;let n=this.getBuffer(e.length);n.copyToChannel(e,0),n.copyToChannel(t,1);let o=new AudioBufferSourceNode(this.ac,{buffer:n});o.connect(this.gainNode),o.onended=()=>this.returnBuffer(n),o.start(this.lastPlayedAt)}setVolume(e){this.gain=e,this.gainNode!==void 0&&(this.gainNode.gain.value=e)}getVolume(){return this.gain}get sampleRate(){return this.ac?this.ac.sampleRate:48e3}getBuffer(e){let t=this.pool.get(e);return t&&t.length>0?t.pop():new AudioBuffer({sampleRate:r.OUT_RATE,numberOfChannels:2,length:e})}returnBuffer(e){let t=this.pool.get(e.length);t||(t=[],this.pool.set(e.length,t)),t.push(e)}};var Wt=class extends EventTarget{constructor(e){super(),this.inRate=1024e3,this.player=e?.player||new Ut,this.squelchControl=new Ui(this.player.sampleRate),this.modeOptions=e?.modeOptions||{},this.mode=Nt("WBFM"),this.demod=this.getScheme(this.mode),this.frequencyOffset=0,this.latestStereo=!1}inRate;player;squelchControl;modeOptions;mode;demod;frequencyOffset;latestStereo;expectingFrequency;setMode(e){this.demod=this.getScheme(e,this.demod),this.mode=e}getMode(){return this.mode}setFrequencyOffset(e){this.frequencyOffset=e}getFrequencyOffset(){return this.frequencyOffset}expectFrequencyAndSetOffset(e,t){this.expectingFrequency={center:e,offset:t}}setVolume(e){this.player.setVolume(e)}getVolume(){return this.player.getVolume()}getScheme(e,t){return e.scheme==t?.getMode().scheme?(t.setMode(e),t):gr(this.inRate,this.player.sampleRate,e,this.modeOptions[e.scheme])}setSampleRate(e){this.inRate=e,this.demod=this.getScheme(this.mode,void 0)}receiveSamples(e){this.expectingFrequency?.center===e.frequency&&(this.frequencyOffset=this.expectingFrequency.offset,this.expectingFrequency=void 0);let{left:t,right:i,stereo:s,snr:n}=this.demod.demodulate(e.I,e.Q,this.frequencyOffset);this.squelchControl.applySquelch(this.mode,t,i,n),this.player.play(t,i),s!=this.latestStereo&&(this.dispatchEvent(new Ni(s)),this.latestStereo=s)}addEventListener(e,t,i){super.addEventListener(e,t,i)}},Ni=class extends CustomEvent{constructor(e){super("stereo-status",{detail:e,bubbles:!0,composed:!0})}},Ui=class{sampleRate;constructor(e){this.sampleRate=e}countdown=0;applySquelch(e,t,i,s){let o=q(e);if(o.hasSquelch()){if(o.getSquelch()<s){this.countdown=.1*this.sampleRate;return}if(this.countdown>0){this.countdown-=t.length;return}t.fill(0),i.fill(0)}}};var Wi=class{make;constructor(e,t,i){this.make=e,this.buffers=[...Array(t).keys()].map(()=>e(i||0)),this.current=0}buffers;current;get(e){let t=this.buffers[this.current];return t.length<e&&(t=this.make(e),this.buffers[this.current]=t),this.current=(this.current+1)%this.buffers.length,t.length==e?t:t.subarray(0,e)}};var P=class extends Wi{constructor(e,t){super(i=>new Float32Array(i),e,t)}},oe=class{constructor(e,t){this.pools=new P(e*2,t)}pools;get(e){return[this.pools.get(e),this.pools.get(e)]}},Hi=class{buffer;constructor(e){this.buffer=e,this.readPos=0,this.writePos=0,this.filled=0}readPos;writePos;filled;get capacity(){return this.buffer.length}get available(){return this.filled}clear(){this.readPos=0,this.writePos=0,this.filled=0}fill(e,t){if(t===void 0||t>=this.buffer.length){this.buffer.fill(e),this.readPos=0,this.writePos=0,this.filled=this.buffer.length;return}let i=t,s=this.writePos;for(;i>0;){let n=Math.min(i,this.buffer.length-this.writePos);this.buffer.subarray(s,s+n).fill(e),s=(s+n)%this.buffer.length,i-=n}this.writePos=s,this.filled=Math.min(this.buffer.length,this.filled+t),this.filled==this.buffer.length&&(this.readPos=this.writePos)}store(e){let t=Math.min(e.length,this.buffer.length),{dstOffset:i}=this.doCopy(t,e,e.length-t,this.buffer,this.writePos);this.writePos=i,this.filled=Math.min(this.buffer.length,this.filled+t),this.filled==this.buffer.length&&(this.readPos=this.writePos)}moveTo(e){let t=Math.min(e.length,this.buffer.length,this.filled);if(t==0)return 0;let{srcOffset:i}=this.doCopy(t,this.buffer,this.readPos,e,0);return this.readPos=i,this.filled-=t,t}consume(e){let t=Math.min(this.filled,e);this.readPos=(this.readPos+t)%this.buffer.length,this.filled-=t}copyTo(e){let t=Math.min(e.length,this.buffer.length),i=(this.writePos+this.buffer.length-t)%this.buffer.length;this.doCopy(t,this.buffer,i,e,0)}doCopy(e,t,i,s,n){for(;e>0;){let o=Math.min(e,t.length-i,s.length-n);s.set(t.subarray(i,i+o),n),i=(i+o)%t.length,n=(n+o)%s.length,e-=o}return{srcOffset:i,dstOffset:n}}},re=class extends Hi{constructor(e){super(new Float32Array(e))}},He=class{constructor(e){this.ringI=new re(e),this.ringQ=new re(e)}ringI;ringQ;get capacity(){return this.ringI.capacity}get available(){return this.ringI.available}clear(){this.ringI.clear(),this.ringQ.clear()}fill(e,t,i){this.ringI.fill(e,i),this.ringQ.fill(t,i)}store(e,t){if(e.length==t.length)this.ringI.store(e),this.ringQ.store(t);else{let i=Math.min(e.length,t.length);this.ringI.store(e.subarray(0,i)),this.ringQ.store(t.subarray(0,i))}}moveTo(e,t){return this.ringI.moveTo(e),this.ringQ.moveTo(t)}consume(e){this.ringI.consume(e),this.ringQ.consume(e)}copyTo(e,t){this.ringI.copyTo(e),this.ringQ.copyTo(t)}};function O(r,e,t,i){i===void 0&&(i=1),t+=(t+1)%2;let s=e/r,n=new Float32Array(t),o=Math.floor(t/2),a=0;for(let h=0;h<t;++h){let c;h==o?c=2*Math.PI*s:(c=Math.sin(2*Math.PI*s*(h-o))/(h-o),c*=.54-.46*Math.cos(2*Math.PI*h/(t-1))),a+=c,n[h]=c}a/=i;for(let h=0;h<t;++h)n[h]/=a;return n}function br(r){r+=(r+1)%2;let e=Math.floor(r/2),t=new Float32Array(r);for(let i=0;i<t.length;++i)(e-i)%2!=0&&(t[i]=2/(Math.PI*(e-i)));return t}function ji(r){let e=new Float32Array(r);for(let t=0;t<r;++t)e[t]=.42-.5*Math.cos(2*Math.PI*t/(r-1))+.08*Math.cos(4*Math.PI*t/(r-1));return e}var wr=new Uint8Array([0,97,115,109,1,0,0,0,1,19,3,96,1,127,1,127,96,3,127,127,127,1,127,96,2,127,127,1,127,3,7,6,2,0,0,1,0,1,5,3,1,0,0,6,26,5,127,1,65,0,11,127,1,65,0,11,127,1,65,0,11,127,1,65,0,11,127,1,65,0,11,7,113,7,8,99,111,101,102,115,80,116,114,0,0,7,100,97,116,97,80,116,114,0,1,8,99,111,110,118,111,108,118,101,0,2,18,99,111,110,118,111,108,118,101,87,105,116,104,83,116,114,105,100,101,0,3,17,99,111,110,118,111,108,118,101,69,120,112,97,110,100,105,110,103,0,4,27,99,111,110,118,111,108,118,101,69,120,112,97,110,100,105,110,103,87,105,116,104,83,116,114,105,100,101,0,5,6,109,101,109,111,114,121,2,0,10,241,12,6,88,0,32,0,36,0,35,0,65,3,107,65,0,35,0,65,4,79,27,36,1,32,1,36,2,2,127,35,0,35,2,108,65,2,116,35,3,65,2,116,106,35,4,65,2,116,106,65,255,135,6,106,65,16,118,34,0,63,0,74,4,64,32,0,63,0,107,64,0,12,1,11,65,0,11,65,0,72,4,64,65,127,15,11,65,128,136,2,11,78,0,32,0,36,3,2,127,35,0,35,2,108,65,2,116,35,3,65,2,116,106,35,4,65,2,116,106,65,255,135,6,106,65,16,118,34,0,63,0,74,4,64,32,0,63,0,107,64,0,12,1,11,65,0,11,65,0,72,4,64,65,127,15,11,35,0,35,2,108,65,2,116,65,128,136,2,106,11,211,2,3,7,127,1,123,1,125,2,127,32,0,36,4,65,127,2,127,35,0,35,2,108,65,2,116,35,3,65,2,116,106,35,4,65,2,116,106,65,255,135,6,106,65,16,118,34,1,63,0,74,4,64,32,1,63,0,107,64,0,12,1,11,65,0,11,65,0,72,13,0,26,35,0,35,2,108,65,2,116,65,128,136,2,106,35,3,65,2,116,106,11,34,4,65,0,72,4,64,65,127,15,11,35,0,35,2,108,65,2,116,65,128,136,2,106,33,3,32,4,33,2,3,64,32,0,32,7,75,4,64,65,128,136,2,33,5,32,3,33,1,65,0,33,6,35,1,4,125,253,12,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,33,8,3,64,32,5,253,0,4,0,32,1,253,0,4,0,32,8,253,133,2,33,8,32,5,65,16,106,33,5,32,1,65,16,106,33,1,32,6,65,4,106,34,6,35,1,73,13,0,11,32,8,253,31,0,32,8,253,31,1,146,32,8,253,31,2,146,32,8,253,31,3,146,67,0,0,0,0,146,5,67,0,0,0,0,11,33,9,3,64,32,6,35,0,73,4,64,32,9,32,5,42,2,0,32,1,42,2,0,148,146,33,9,32,5,65,4,106,33,5,32,1,65,4,106,33,1,32,6,65,1,106,33,6,12,1,11,11,32,2,32,9,56,2,0,32,2,65,4,106,33,2,32,3,65,4,106,33,3,32,7,65,1,106,33,7,12,1,11,11,32,4,11,220,2,3,6,127,1,123,1,125,2,127,32,0,36,4,65,127,2,127,35,0,35,2,108,65,2,116,35,3,65,2,116,106,35,4,65,2,116,106,65,255,135,6,106,65,16,118,34,3,63,0,74,4,64,32,3,63,0,107,64,0,12,1,11,65,0,11,65,0,72,13,0,26,35,0,35,2,108,65,2,116,65,128,136,2,106,35,3,65,2,116,106,11,34,5,65,0,72,4,64,65,127,15,11,35,0,35,2,108,65,2,116,65,128,136,2,106,32,2,65,2,116,106,33,4,32,5,33,2,3,64,32,0,32,8,75,4,64,65,128,136,2,33,6,32,4,33,3,65,0,33,7,35,1,4,125,253,12,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,33,9,3,64,32,6,253,0,4,0,32,3,253,0,4,0,32,9,253,133,2,33,9,32,6,65,16,106,33,6,32,3,65,16,106,33,3,32,7,65,4,106,34,7,35,1,73,13,0,11,32,9,253,31,0,32,9,253,31,1,146,32,9,253,31,2,146,32,9,253,31,3,146,67,0,0,0,0,146,5,67,0,0,0,0,11,33,10,3,64,32,7,35,0,73,4,64,32,10,32,6,42,2,0,32,3,42,2,0,148,146,33,10,32,6,65,4,106,33,6,32,3,65,4,106,33,3,32,7,65,1,106,33,7,12,1,11,11,32,2,32,10,56,2,0,32,2,65,4,106,33,2,32,4,32,1,65,2,116,106,33,4,32,8,65,1,106,33,8,12,1,11,11,32,5,11,252,2,3,9,127,1,123,1,125,2,127,32,0,35,2,108,36,4,65,127,2,127,35,0,35,2,108,65,2,116,35,3,65,2,116,106,35,4,65,2,116,106,65,255,135,6,106,65,16,118,34,1,63,0,74,4,64,32,1,63,0,107,64,0,12,1,11,65,0,11,65,0,72,13,0,26,35,0,35,2,108,65,2,116,65,128,136,2,106,35,3,65,2,116,106,11,34,5,65,0,72,4,64,65,127,15,11,35,0,35,2,108,65,2,116,65,128,136,2,106,33,3,32,5,33,1,3,64,32,0,32,9,75,4,64,32,1,33,4,65,128,136,2,33,6,65,0,33,8,3,64,32,8,35,2,73,4,64,32,3,33,2,65,0,33,7,35,1,4,125,253,12,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,33,10,3,64,32,6,253,0,4,0,32,2,253,0,4,0,32,10,253,133,2,33,10,32,6,65,16,106,33,6,32,2,65,16,106,33,2,32,7,65,4,106,34,7,35,1,73,13,0,11,32,10,253,31,0,32,10,253,31,1,146,32,10,253,31,2,146,32,10,253,31,3,146,67,0,0,0,0,146,5,67,0,0,0,0,11,33,11,3,64,32,7,35,0,73,4,64,32,11,32,6,42,2,0,32,2,42,2,0,148,146,33,11,32,6,65,4,106,33,6,32,2,65,4,106,33,2,32,7,65,1,106,33,7,12,1,11,11,32,4,32,11,56,2,0,32,4,65,4,106,33,4,32,8,65,1,106,33,8,12,1,11,11,32,1,35,2,65,2,116,106,33,1,32,3,65,4,106,33,3,32,9,65,1,106,33,9,12,1,11,11,32,5,11,149,3,3,7,127,1,125,1,123,2,127,32,0,35,2,108,36,4,65,127,2,127,35,0,35,2,108,65,2,116,35,3,65,2,116,106,35,4,65,2,116,106,65,255,135,6,106,65,16,118,34,3,63,0,74,4,64,32,3,63,0,107,64,0,12,1,11,65,0,11,65,0,72,13,0,26,35,0,35,2,108,65,2,116,65,128,136,2,106,35,3,65,2,116,106,11,34,6,65,0,72,4,64,65,127,15,11,35,0,35,2,108,65,2,116,65,128,136,2,106,33,4,32,6,33,3,3,64,32,2,35,2,79,4,64,32,2,35,2,107,33,2,32,4,65,4,106,33,4,12,1,11,11,3,64,32,0,32,7,75,4,64,35,0,32,2,108,65,2,116,65,128,136,2,106,33,9,32,4,33,5,65,0,33,8,35,1,4,125,253,12,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,33,11,3,64,32,9,253,0,4,0,32,5,253,0,4,0,32,11,253,133,2,33,11,32,9,65,16,106,33,9,32,5,65,16,106,33,5,32,8,65,4,106,34,8,35,1,73,13,0,11,32,11,253,31,0,32,11,253,31,1,146,32,11,253,31,2,146,32,11,253,31,3,146,67,0,0,0,0,146,5,67,0,0,0,0,11,33,10,3,64,32,8,35,0,73,4,64,32,10,32,9,42,2,0,32,5,42,2,0,148,146,33,10,32,9,65,4,106,33,9,32,5,65,4,106,33,5,32,8,65,1,106,33,8,12,1,11,11,32,3,32,10,56,2,0,32,3,65,4,106,33,3,32,1,32,2,106,33,2,3,64,32,2,35,2,79,4,64,32,2,35,2,107,33,2,32,4,65,4,106,33,4,12,1,11,11,32,7,65,1,106,33,7,12,1,11,11,32,6,11]),yr=new Uint8Array([0,97,115,109,1,0,0,0,1,17,4,96,0,1,127,96,0,0,96,1,127,1,127,96,1,127,0,3,11,10,0,2,0,0,0,0,0,3,1,1,5,3,1,0,0,6,16,3,127,1,65,0,11,127,1,65,0,11,127,1,65,0,11,7,155,1,11,12,103,101,116,70,102,116,76,101,110,103,116,104,0,0,8,99,111,101,102,115,80,116,114,0,1,11,114,101,97,108,68,97,116,97,80,116,114,0,2,11,105,109,97,103,68,97,116,97,80,116,114,0,3,12,101,120,112,110,67,111,101,102,115,80,116,114,0,4,15,101,120,112,110,82,101,97,108,68,97,116,97,80,116,114,0,5,15,101,120,112,110,73,109,97,103,68,97,116,97,80,116,114,0,6,3,102,102,116,0,7,13,101,120,112,97,110,100,82,101,97,108,70,102,116,0,8,15,99,111,108,108,97,112,115,101,82,101,97,108,70,102,116,0,9,6,109,101,109,111,114,121,2,0,10,171,13,10,4,0,35,0,11,94,0,32,0,36,1,32,0,65,1,118,65,4,106,36,0,2,127,35,0,65,3,116,65,0,35,2,27,34,0,32,0,32,0,35,0,65,2,116,34,0,35,1,65,2,116,32,0,106,106,106,106,106,65,255,135,6,106,65,16,118,34,0,63,0,74,4,64,32,0,63,0,107,64,0,12,1,11,65,0,11,65,0,72,4,64,65,127,15,11,65,128,136,2,11,12,0,35,1,65,2,116,65,128,136,2,106,11,18,0,35,1,65,2,116,65,128,136,2,106,35,0,65,2,116,106,11,98,1,1,127,65,1,36,2,2,127,35,0,65,2,116,34,0,35,1,65,2,116,106,32,0,106,35,0,65,3,116,34,0,106,32,0,106,32,0,106,65,255,135,6,106,65,16,118,34,0,63,0,74,4,64,32,0,63,0,107,64,0,12,1,11,65,0,11,65,0,72,4,64,65,127,15,11,35,0,65,2,116,34,0,35,1,65,2,116,65,128,136,2,106,106,32,0,106,11,36,1,1,127,35,0,65,2,116,34,0,35,1,65,2,116,65,128,136,2,106,32,0,106,106,35,0,65,3,116,65,0,35,2,27,106,11,41,1,1,127,35,0,65,3,116,65,0,35,2,27,34,0,32,0,35,0,65,2,116,34,0,35,1,65,2,116,65,128,136,2,106,32,0,106,106,106,106,11,253,4,3,13,127,8,123,10,125,67,0,0,128,191,67,0,0,128,63,32,0,27,34,29,253,19,33,20,35,1,65,2,116,65,128,136,2,106,34,12,35,0,65,2,116,106,33,9,65,0,33,0,3,64,32,0,35,0,73,4,64,32,12,32,0,65,1,106,65,2,116,34,8,106,42,2,0,33,23,32,12,32,0,65,2,106,65,2,116,34,7,106,42,2,0,33,28,32,12,32,0,65,3,106,65,2,116,34,6,106,42,2,0,33,26,32,0,65,2,116,34,1,32,9,106,34,5,42,2,0,33,27,32,8,32,9,106,34,4,42,2,0,33,25,32,7,32,9,106,34,3,42,2,0,33,31,32,6,32,9,106,34,2,42,2,0,33,30,32,1,32,12,106,34,1,42,2,0,33,22,32,1,32,22,32,23,146,34,24,32,28,146,32,26,146,56,2,0,32,8,32,12,106,32,22,32,23,147,34,23,32,29,32,30,32,31,147,148,34,22,147,56,2,0,32,7,32,12,106,32,24,32,28,147,32,26,147,56,2,0,32,6,32,12,106,32,23,32,22,146,56,2,0,32,5,32,27,32,25,146,34,24,32,31,146,32,30,146,56,2,0,32,4,32,27,32,25,147,34,23,32,29,32,28,32,26,147,148,34,22,147,56,2,0,32,3,32,24,32,31,147,32,30,147,56,2,0,32,2,32,23,32,22,146,56,2,0,32,0,65,4,106,33,0,12,1,11,11,65,8,33,13,3,64,32,13,35,0,77,4,64,32,13,65,2,116,65,224,135,2,106,34,2,32,13,65,1,118,34,6,65,2,116,106,33,1,65,0,33,8,3,64,32,8,35,0,73,4,64,32,2,33,0,32,1,33,3,32,8,65,2,116,34,5,32,12,106,34,10,32,6,65,2,116,34,4,106,33,7,32,4,32,5,32,9,106,34,11,106,33,5,65,0,33,4,3,64,32,4,32,6,73,4,64,32,11,253,0,4,0,33,21,32,10,32,10,253,0,4,0,34,15,32,0,253,0,4,0,34,14,32,7,253,0,4,0,34,19,253,230,1,32,3,253,0,4,0,32,20,253,230,1,34,18,32,5,253,0,4,0,34,17,253,230,1,253,229,1,34,16,253,228,1,253,11,4,0,32,7,32,15,32,16,253,229,1,253,11,4,0,32,11,32,21,32,14,32,17,253,230,1,32,18,32,19,253,230,1,253,228,1,34,14,253,228,1,253,11,4,0,32,5,32,21,32,14,253,229,1,253,11,4,0,32,0,65,16,106,33,0,32,3,65,16,106,33,3,32,10,65,16,106,33,10,32,11,65,16,106,33,11,32,7,65,16,106,33,7,32,5,65,16,106,33,5,32,4,65,4,106,33,4,12,1,11,11,32,8,32,13,106,33,8,12,1,11,11,32,13,65,1,116,33,13,12,1,11,11,11,175,3,2,7,125,13,127,35,0,65,2,116,34,8,35,1,65,2,116,65,128,136,2,106,34,9,106,33,11,32,9,35,0,34,14,65,1,107,65,2,116,34,7,106,33,17,32,7,32,11,106,33,16,35,0,65,1,116,65,1,107,65,2,116,34,7,32,8,32,11,106,34,10,35,0,65,3,116,65,0,35,2,27,34,12,106,34,13,106,33,15,32,7,32,12,32,13,106,34,19,106,33,18,32,13,32,9,42,2,0,34,0,32,11,42,2,0,34,1,146,67,0,0,0,63,148,56,2,0,32,19,67,0,0,0,0,56,2,0,32,14,65,2,116,34,7,32,13,106,32,0,32,1,147,67,0,0,0,63,148,56,2,0,32,7,32,19,106,67,0,0,0,0,56,2,0,32,10,65,4,106,33,7,32,8,32,10,106,65,4,106,33,10,32,9,65,4,106,33,12,32,11,65,4,106,33,11,32,13,65,4,106,33,13,32,19,65,4,106,33,9,65,1,33,8,3,64,32,8,32,14,73,4,64,32,12,42,2,0,34,0,32,17,42,2,0,34,1,147,33,4,32,13,32,0,32,1,146,32,7,42,2,0,34,5,32,11,42,2,0,34,3,32,16,42,2,0,34,2,146,34,1,148,146,32,10,42,2,0,34,0,32,4,148,146,67,0,0,128,62,148,34,6,56,2,0,32,9,32,3,32,2,147,32,5,32,4,148,147,32,0,32,1,148,146,67,0,0,128,62,148,34,0,56,2,0,32,15,32,6,56,2,0,32,18,32,0,140,56,2,0,32,7,65,4,106,33,7,32,10,65,4,106,33,10,32,12,65,4,106,33,12,32,11,65,4,106,33,11,32,17,65,4,107,33,17,32,16,65,4,107,33,16,32,13,65,4,106,33,13,32,9,65,4,106,33,9,32,15,65,4,107,33,15,32,18,65,4,107,33,18,32,8,65,1,106,33,8,12,1,11,11,11,194,2,2,6,125,10,127,35,0,34,13,65,1,107,65,2,116,34,11,35,1,65,2,116,65,128,136,2,106,34,10,35,0,65,2,116,34,9,106,34,8,32,9,106,34,7,35,0,65,3,116,65,0,35,2,27,34,6,106,34,12,106,33,14,32,6,32,12,106,34,6,32,11,106,33,11,32,10,32,12,42,2,0,34,1,32,12,32,13,65,2,116,106,42,2,0,34,0,146,56,2,0,32,8,32,1,32,0,147,56,2,0,32,7,65,4,106,33,15,32,7,32,9,106,65,4,106,33,9,32,12,65,4,106,33,12,32,6,65,4,106,33,7,32,10,65,4,106,33,10,32,8,65,4,106,33,8,65,1,33,6,3,64,32,6,32,13,73,4,64,32,12,42,2,0,34,1,32,14,42,2,0,34,0,147,33,2,32,10,32,1,32,0,146,32,15,42,2,0,34,4,32,7,42,2,0,34,3,32,11,42,2,0,34,1,146,34,0,148,147,32,9,42,2,0,34,5,32,2,148,146,56,2,0,32,8,32,3,32,1,147,32,4,32,2,148,146,32,5,32,0,148,146,56,2,0,32,15,65,4,106,33,15,32,9,65,4,106,33,9,32,12,65,4,106,33,12,32,7,65,4,106,33,7,32,14,65,4,107,33,14,32,11,65,4,107,33,11,32,10,65,4,106,33,10,32,8,65,4,106,33,8,32,6,65,1,106,33,6,12,1,11,11,11]);var Kn=new WebAssembly.Module(wr);function ue(r){if(r<0)throw"could not reserve memory";return r}var Vi=class{wasm;constructor(e){this.wasm=e}setCoefs(e){let t=ue(this.wasm.coefsPtr(e.length,1));new Float32Array(this.wasm.memory.buffer,t,e.length).set(e)}setCoefArray(e){let t=e.map(o=>o.length).reduce((o,a)=>Math.min(o,a)),i=e.length,s=ue(this.wasm.coefsPtr(t,i)),n=new Float32Array(this.wasm.memory.buffer,s,i*t);for(let o=0;o<i;o++)n.set(e[o].subarray(0,t),o*t)}convolve(e,t){let i=ue(this.wasm.dataPtr(e.length));new Float32Array(this.wasm.memory.buffer,i,e.length).set(e);let s=ue(this.wasm.convolve(t));return new Float32Array(this.wasm.memory.buffer,s,t)}convolveWithStride(e,t,i,s){let n=ue(this.wasm.dataPtr(e.length));new Float32Array(this.wasm.memory.buffer,n,e.length).set(e);let o=ue(this.wasm.convolveWithStride(t,i,s));return new Float32Array(this.wasm.memory.buffer,o,t)}convolveExpanding(e,t,i){let s=ue(this.wasm.dataPtr(e.length));new Float32Array(this.wasm.memory.buffer,s,e.length).set(e);let n=ue(this.wasm.convolveExpanding(t));return new Float32Array(this.wasm.memory.buffer,n,t*i)}convolveExpandingWithStride(e,t,i,s){let n=ue(this.wasm.dataPtr(e.length));new Float32Array(this.wasm.memory.buffer,n,e.length).set(e);let o=ue(this.wasm.convolveExpandingWithStride(t,i,s));return new Float32Array(this.wasm.memory.buffer,o,t)}};function xr(){return new Vi(new WebAssembly.Instance(Kn).exports)}var Jn=new WebAssembly.Module(yr);function Sr(r){if(r<0)throw"could not reserve memory";return r}var Zi=class{wasm;constructor(e){this.wasm=e}setCoefs(e){let t=Sr(this.wasm.coefsPtr(e.length));this.setArray(t,e.length,e)}setExpnCoefs(e){let t=Sr(this.wasm.expnCoefsPtr());this.setArray(t,e.length,e)}fft(e,t,i){let s=this.wasm.getFftLength(),n=this.setArray(this.wasm.realDataPtr(),s,e),o=this.setArray(this.wasm.imagDataPtr(),s,t);return this.wasm.fft(i),[n,o]}realFftPost(){let e=this.wasm.getFftLength();this.wasm.expandRealFft();let t=this.getArray(this.wasm.expnRealDataPtr(),e*2),i=this.getArray(this.wasm.expnImagDataPtr(),e*2);return[t,i]}reverseRealFftPre(e,t){let i=this.wasm.getFftLength();this.setArray(this.wasm.expnRealDataPtr(),2*i,e),this.setArray(this.wasm.expnImagDataPtr(),2*i,t),this.wasm.collapseRealFft();let s=this.getArray(this.wasm.realDataPtr(),i),n=this.getArray(this.wasm.imagDataPtr(),i);return[s,n]}getArray(e,t){return new Float32Array(this.wasm.memory.buffer,e,t)}setArray(e,t,i){let s=this.getArray(e,t);return i.length>t?(s.set(i.subarray(0,t)),s):(i.length<t&&s.fill(0,i.length),s.set(i),s)}};function Qi(){return new Zi(new WebAssembly.Instance(Jn).exports)}function $t(r){if(r<4&&(r=4),!(r-1&r))return r;let e=1;for(;e<r;)e<<=1;return e}var Te=class r{length;static ofLength(e){return new r($t(e))}constructor(e){this.length=e,this.revIndex=$r(e),this.wasmFft=Qi(),this.wasmFft.setCoefs(Mr(e)),this.out=new oe(4,e)}revIndex;wasmFft;out;transform(e,t){let i=this.length,[s,n]=this.out.get(i);if(s.fill(0),n.fill(0),t===void 0)for(let a=0;a<i&&a<e.length;++a){let h=this.revIndex[a];s[h]=e[a]/i}else for(let a=0;a<i&&a<e.length&&a<t.length;++a){let h=this.revIndex[a];s[h]=e[a]/i,n[h]=t[a]/i}let o=this.wasmFft.fft(s,n,!1);return s.set(o[0]),n.set(o[1]),[s,n]}reverse(e,t){let i=this.length,[s,n]=this.out.get(i);s.fill(0),n.fill(0);for(let a=0;a<i&&a<e.length&&a<t.length;++a){let h=this.revIndex[a];s[h]=e[a],n[h]=t[a]}let o=this.wasmFft.fft(s,n,!0);return s.set(o[0]),n.set(o[1]),[s,n]}},et=class r{length;static ofLength(e){return new r($t(e))}constructor(e){this.length=e;let t=e/2;this.revIndex=$r(t),this.wasmFft=Qi(),this.wasmFft.setCoefs(Mr(t)),this.wasmFft.setExpnCoefs(eo(t)),this.copyEven=new Float32Array(t),this.copyOdd=new Float32Array(t),this.out=new oe(2,t),this.outReal=new P(2,e)}revIndex;wasmFft;out;outReal;copyEven;copyOdd;transform(e){let t=this.length,i=t/2;this.copyEven.fill(0),this.copyOdd.fill(0);for(let o=0;o<i;++o){let a=this.revIndex[o];this.copyEven[a]=e[2*o]/i,this.copyOdd[a]=e[2*o+1]/i}this.wasmFft.fft(this.copyEven,this.copyOdd,!1);let s=this.wasmFft.realFftPost(),n=this.out.get(t);return n[0].set(s[0]),n[1].set(s[1]),n}reverse(e,t){let i=this.length,s=i/2,[n,o]=this.wasmFft.reverseRealFftPre(e,t);for(let d=0;d<s;++d){let u=this.revIndex[d];this.copyEven[u]=n[d],this.copyOdd[u]=o[d]}let[a,h]=this.wasmFft.fft(this.copyEven,this.copyOdd,!0),c=this.outReal.get(i);for(let d=0;d<s;++d)c[2*d]=a[d],c[2*d+1]=h[d];return c}};function Mr(r){let e=Rr(r),t=2*r-8,i=new Float32Array(t),s=0;for(let n=0,o=4;n<e-2;++n,o*=2){for(let a=0;a<o;++a)i[s++]=Math.cos(-Math.PI*a/o);for(let a=0;a<o;++a)i[s++]=Math.sin(-Math.PI*a/o)}return i}function eo(r){let e=new Float32Array(2*(r+1)),t=0;for(let i=0;i<r;++i)e[t++]=Math.cos(-Math.PI*i/r);for(let i=0;i<r;++i)e[t++]=Math.sin(-Math.PI*i/r);return e}function $r(r){let e=Rr(r),t=new Int32Array(r);for(let i=0;i<r;++i)t[i]=to(i,e);return t}function Rr(r){let e=0;for(let t=r-1;t>0;t>>=1)++e;return e}function to(r,e){let t=0;for(let i=0;i<e;++i)t<<=1,t|=r&1,r>>=1;return t}function Ht(r,e){if(e==0&&r==0)return 0;let t=Math.abs(e)<Math.abs(r),i=t?e/r:r/e,s=i*i,n=i*(.9999993329+s*(-.3332985605+s*(.1994653599+s*(-.1390853351+s*(.0964200441+s*(-.0559098861+s*(.0218612288+s*-.004054058)))))));return t&&(i>=0?n=Math.PI/2-n:n=-Math.PI/2-n),e>=0?n:r>=0?n+Math.PI:n-Math.PI}var tt=class{offset;delay;constructor(e,t){this.offset=e,this.delay=t,this.pool=new P(2,2*this.offset),this.curSamples=this.pool.get(this.offset),this.convolver=xr()}pool;curSamples;convolver;getDelay(){return this.delay}loadSamples(e){let t=e.length+this.offset;if(this.curSamples.length!=t){let i=this.pool.get(t);i.set(this.curSamples.subarray(this.curSamples.length-this.offset)),this.curSamples=i}else this.curSamples.copyWithin(0,e.length);this.curSamples.set(e,this.offset)}},je=class r extends tt{coefs;constructor(e){super(e.length-1,Math.floor(e.length/2)),this.coefs=e,this.convolver.setCoefs(e)}setCoefficients(e){this.convolver.setCoefs(e);let t=this.curSamples;this.coefs=e,this.offset=this.coefs.length-1,this.delay=Math.floor(this.coefs.length/2),this.curSamples=this.pool.get(this.offset),this.loadSamples(t)}clone(){return new r(this.coefs)}getDelay(){return this.delay}inPlace(e){this.loadSamples(e),e.set(this.convolver.convolve(this.curSamples,e.length))}},it=class r{constructor(e){this.fft=et.ofLength(e.length*2),this.kernel=this.computeKernel(e),this.overlap=e.length-1,this.input=new re(this.fft.length),this.input.fill(0,this.overlap),this.work=new Float32Array(this.fft.length),this.output=new re((this.fft.length-this.overlap)*2),this.output.fill(0,this.fft.length-this.overlap)}fft;kernel;overlap;input;work;output;computeKernel(e){let t=new Float32Array(this.fft.length);t.set(e),t.subarray(0,e.length).reverse();for(let s=0;s<t.length;++s)t[s]*=t.length;let i=this.fft.transform(t);return[new Float32Array(i[0]),new Float32Array(i[1])]}setCoefficients(e){let t=$t(e.length*2),i=e.length-1;if(t==this.fft.length&&i==this.overlap){this.kernel=this.computeKernel(e);return}this.fft=et.ofLength(t),this.overlap=i,this.kernel=this.computeKernel(e);let s=new Float32Array(this.input.available);this.input.moveTo(s),this.input=new re(this.fft.length),i>s.length&&this.input.fill(0,i-s.length),this.input.store(s),this.work=new Float32Array(this.fft.length),this.output=new re((this.fft.length-this.overlap)*2),this.output.fill(0,this.fft.length-this.overlap)}clone(){let e=new r(new Float32Array(this.overlap+1));return e.kernel=this.kernel,e}getDelay(){return this.fft.length-this.overlap/2}inPlace(e){let t=0,i=0;for(;e.length-t>0;){if(this.input.available<this.input.capacity){let s=Math.min(e.length-t,this.input.capacity-this.input.available);this.input.store(e.subarray(t,t+s)),t+=s}if(this.input.available==this.input.capacity){this.input.copyTo(this.work),this.input.consume(this.input.capacity-this.overlap);let s=this.fft.transform(this.work);for(let o=0;o<s[0].length;++o){let a=s[0][o],h=s[1][o],c=this.kernel[0][o],d=this.kernel[1][o];s[0][o]=a*c-h*d,s[1][o]=h*c+a*d}let n=this.fft.reverse(s[0],s[1]);this.output.store(n.subarray(this.overlap))}if(i<e.length){let s=this.output.moveTo(e.subarray(i,t));i+=s}}}},pe=class r{constructor(e){this.filterI=new je(e),this.filterQ=this.filterI.clone()}filterI;filterQ;setCoefficients(e){this.filterI.setCoefficients(e),this.filterQ.setCoefficients(e)}clone(){let e=new r(new Float32Array(3));return e.filterI=this.filterI.clone(),e.filterQ=this.filterQ.clone(),e}getDelay(){return this.filterI.getDelay()}inPlace(e,t){this.filterI.inPlace(e),this.filterQ.inPlace(t)}},fe=class r{constructor(e){this.fft=Te.ofLength(e.length*2),this.kernel=this.computeKernel(e),this.overlap=e.length-1,this.input=new He(this.fft.length),this.input.fill(0,0,this.overlap),this.workI=new Float32Array(this.fft.length),this.workQ=new Float32Array(this.fft.length),this.output=new He((this.fft.length-this.overlap)*2),this.output.fill(0,0,this.fft.length-this.overlap)}fft;kernel;overlap;input;workI;workQ;output;computeKernel(e){let t=new Float32Array(this.fft.length);t.set(e),t.subarray(0,e.length).reverse();for(let s=0;s<t.length;++s)t[s]*=t.length;let i=et.ofLength(this.fft.length).transform(t);return[new Float32Array(i[0]),new Float32Array(i[1])]}setCoefficients(e){let t=$t(e.length*2),i=e.length-1;if(t==this.fft.length&&i==this.overlap){this.kernel=this.computeKernel(e);return}this.fft=Te.ofLength(t),this.overlap=i,this.kernel=this.computeKernel(e);let s=new Float32Array(this.input.available),n=new Float32Array(this.input.available);this.input.moveTo(s,n),this.input=new He(this.fft.length),i>s.length&&this.input.fill(0,0,i-s.length),this.input.store(s,n),this.workI=new Float32Array(this.fft.length),this.workQ=new Float32Array(this.fft.length),this.output=new He((this.fft.length-this.overlap)*2),this.output.fill(0,0,this.fft.length-this.overlap)}clone(){let e=new r(new Float32Array(this.overlap+1));return e.kernel=this.kernel,e}getDelay(){return this.fft.length-this.overlap/2}inPlace(e,t){let i=Math.min(e.length,t.length),s=0,n=0;for(;i-s>0;){if(this.input.available<this.input.capacity){let o=Math.min(i-s,this.input.capacity-this.input.available);this.input.store(e.subarray(s,s+o),t.subarray(s,s+o)),s+=o}if(this.input.available==this.input.capacity){this.input.copyTo(this.workI,this.workQ),this.input.consume(this.input.capacity-this.overlap);let o=this.fft.transform(this.workI,this.workQ);for(let h=0;h<o[0].length;++h){let c=o[0][h],d=o[1][h],u=this.kernel[0][h],g=this.kernel[1][h];o[0][h]=c*u-d*g,o[1][h]=d*u+c*g}let a=this.fft.reverse(o[0],o[1]);this.output.store(a[0].subarray(this.overlap),a[1].subarray(this.overlap))}if(n<i){let o=this.output.moveTo(e.subarray(n,s),t.subarray(n,s));n+=o}}}},jt=class r{constructor(e){this.buffer=new Float32Array(e),this.ptr=0}buffer;ptr;clone(){return new r(this.getDelay())}getDelay(){return this.buffer.length}inPlace(e){for(let t=0;t<e.length;++t){let i=e[t];e[t]=this.buffer[this.ptr],this.buffer[this.ptr]=i,this.ptr=(this.ptr+1)%this.buffer.length}}},st=class r{sampleRate;constructor(e,t,i){this.sampleRate=e,this.dcBlocker=new Gi(e),this.alpha=Ct(e,t),this.counter=0,this.maxPower=0,this.maxGain=i||100}dcBlocker;alpha;counter;maxPower;maxGain;clone(){let e=new r(this.sampleRate,1,this.maxGain);return e.alpha=this.alpha,e}getDelay(){return 0}inPlace(e){let t=this.alpha,i=this.maxPower,s=this.counter,n;this.dcBlocker.inPlace(e);for(let o=0;o<e.length;++o){let a=e[o],h=a*a;h>.9*i?(s=this.sampleRate,h>i&&(i=h)):s>0?--s:i-=t*i,n=Math.min(this.maxGain,1/Math.sqrt(i)),e[o]*=n}this.maxPower=i,this.counter=s}},Gi=class r{constructor(e){this.alpha=Ct(e,.5),this.dc=0}alpha;dc;clone(){let e=new r(1e3);return e.alpha=this.alpha,e.dc=this.dc,e}getDelay(){return 0}inPlace(e){let t=this.alpha,i=this.dc;for(let s=0;s<e.length;++s)i+=t*(e[s]-i),e[s]-=i;this.dc=i}};function Ct(r,e){return 1-Math.exp(-1/(r*e))}var Xi=class r{sampleRate;constructor(e,t,i,s){this.sampleRate=e,this.q=[t,i,s],this.v=[0,0]}q;v;clone(){return new r(this.sampleRate,...this.q)}getDelay(){return 0}inPlace(e){let t=this.q,i=this.v[0],s=this.v[1];for(let n=0;n<e.length;++n){let o=e[n];e[n]=s=t[0]*o+t[1]*i+t[2]*s,i=o}this.v[0]=i,this.v[1]=s}},Yi=class r{sampleRate;constructor(e,t,i,s,n,o){this.sampleRate=e,this.q=[t,i,s,n,o],this.v=[0,0,0,0]}q;v;clone(){return new r(this.sampleRate,...this.q)}getDelay(){return 0}inPlace(e){let t=this.q,i=this.v[0],s=this.v[1],n=this.v[2],o=this.v[3];for(let a=0;a<e.length;++a){let h=e[a],c=e[a]=t[0]*h+t[1]*i+t[2]*s+t[3]*n+t[4]*o;o=n,n=c,s=i,i=h}this.v[0]=i,this.v[1]=s,this.v[2]=n,this.v[3]=o}};function io(r,e){let t=2*Math.PI*e/r,s=1/(2*r*Math.tan(t/2)),n=1+2*s*r,o=1-2*s*r;return[1/n,1/n,-o/n]}function so(r,e,t){let i=2*Math.PI*e/r,s=Math.sin(i)/(2*t),n=(1-Math.cos(i))/2,o=1-Math.cos(i),a=(1-Math.cos(i))/2,h=1+s,c=-2*Math.cos(i),d=1-s;return[n/h,o/h,a/h,-c/h,-d/h]}var Rt=class extends Xi{constructor(e,t){super(e,...io(e,1/(2*Math.PI*t)))}};var Ki=class extends Yi{constructor(e,t,i){super(e,...so(e,t,i))}},Z=class{sampleRate;constructor(e){this.sampleRate=e,this.cosine=1,this.sine=0}cosine;sine;inPlace(e,t,i){let s=this.cosine,n=this.sine,o=Math.cos(2*Math.PI*i/this.sampleRate),a=Math.sin(2*Math.PI*i/this.sampleRate);for(let c=0;c<e.length;++c){let d=e[c]*s-t[c]*n;t[c]=e[c]*n+t[c]*s,e[c]=d;let u=s*a+n*o;s=s*o-n*a,n=u}let h=Math.hypot(s,n);this.cosine=s/h,this.sine=n/h}},Vt=class{sampleRate;targetFreq;constructor(e,t,i){this.sampleRate=e,this.targetFreq=t,this.iqPool=new oe(2),this.downShifter=new Z(e),this.upShifter=new Z(e),this.filterI=new Ki(e,i*100,1),this.filterQ=this.filterI.clone(),this.prev=[1,0],this.tolerance=2*Math.PI*i/e,this.speedEstimate=0,this.speedDecay=Ct(e,.25),this.isLocked=!1}iqPool;downShifter;upShifter;filterI;filterQ;prev;tolerance;speedEstimate;speedDecay;isLocked;get locked(){return this.isLocked}extract(e){let t=this.speedDecay,i=this.prev[0],s=this.prev[1],n=this.speedEstimate,o=this.iqPool.get(e.length),a=o[0],h=o[1];a.set(e),h.fill(0),this.downShifter.inPlace(a,h,-this.targetFreq),this.filterI.inPlace(a),this.filterQ.inPlace(h);for(let c=0;c<a.length;++c){let d=Math.hypot(a[c],h[c]);d>0?(a[c]/=d,h[c]/=d,n+=t*(Ht(h[c]*i-a[c]*s,a[c]*i+h[c]*s)-n)):n+=t*(2*this.tolerance-n),i=a[c],s=h[c]}return this.upShifter.inPlace(a,h,this.targetFreq),this.prev[0]=i,this.prev[1]=s,this.speedEstimate=n,this.isLocked=n>=-this.tolerance&&n<=this.tolerance,o}};var Me;(function(r){r[r.Upper=0]="Upper",r[r.Lower=1]="Lower"})(Me||(Me={}));var Zt=class{constructor(e,t,i){let s=br(t);this.filterHilbert=i?.useFftFilter?new it(s):new je(s),this.filterDelay=new jt(this.filterHilbert.getDelay()),this.hilbertMul=e==Me.Upper?-1:1}filterHilbert;filterDelay;hilbertMul;setSideband(e){this.hilbertMul=e==Me.Upper?-1:1}demodulate(e,t,i){this.filterDelay.inPlace(e),this.filterHilbert.inPlace(t);for(let s=0;s<i.length;++s)i[s]=(e[s]+t[s]*this.hilbertMul)/2}},Qt=class{constructor(e){this.alpha=Ct(e,.5),this.carrierAmplitude=0}alpha;carrierAmplitude;demodulate(e,t,i){let s=this.alpha,n=this.carrierAmplitude;for(let o=0;o<i.length;++o){let a=e[o],h=t[o],c=a*a+h*h,d=Math.sqrt(c);n+=s*(d-n),i[o]=n==0?0:d/n-1}this.carrierAmplitude=n}},rt=class{constructor(e){this.mul=1/(2*Math.PI*e),this.lI=0,this.lQ=0}mul;lI;lQ;setMaxDeviation(e){this.mul=1/(2*Math.PI*e)}demodulate(e,t,i){let s=this.mul,n=this.lI,o=this.lQ;for(let a=0;a<e.length;++a){let h=n*e[a]+o*t[a],c=n*t[a]-e[a]*o;n=e[a],o=t[a],i[a]=Ht(c,h)*s}this.lI=n,this.lQ=o}},Gt=class{constructor(e,t){this.pool=new P(4),this.detector=new Vt(e,t,2)}pool;detector;separate(e){let t=this.pool.get(e.length),i=this.detector.extract(e),s=i[0],n=i[1];for(let o=0;o<e.length;++o)t[o]=e[o]*s[o]*n[o]*4;return{found:this.detector.locked,diff:t}}};function Q(r,e){let t=0;for(let i=0;i<r.length;++i){let s=r[i],n=e[i];t+=s*s+n*n}return t/r.length}var $e=class extends Error{constructor(e,t,i){super(e,i!==void 0?i:typeof t=="object"?t:void 0),typeof t=="number"&&(this.type=t,this.name=`RadioError.${me[t]}`)}type},me;(function(r){r[r.TransferError=0]="TransferError",r[r.DemodulationError=1]="DemodulationError"})(me||(me={}));var Ji=class r{ratio;constructor(e,t){if(this.ratio=e,e!=Math.floor(e))throw new $e(`Non-integer downsample ratio: ${e}`,me.DemodulationError);this.filter=new ss(t),this.pool=new P(2),this.residual=0}filter;pool;residual;resample(e){let t=this.ratio,i=(t-this.residual)%t,s=Math.floor((this.residual+e.length-1)/t)-Math.floor((this.residual-1)/t),n=this.pool.get(s);return n.set(this.filter.filter(e,s,t,i)),this.residual=(this.residual+e.length)%t,n}getDelay(){return this.filter.getDelay()/this.ratio}clone(){let e=new r(this.ratio,new Float32Array(1));return e.filter=this.filter.clone(),e}},es=class r{ratio;constructor(e,t){if(this.ratio=e,e!=Math.floor(e))throw new $e(`Non-integer upsample ratio: ${e}`,me.DemodulationError);this.filter=new Xt(t,e),this.pool=new P(2)}filter;pool;resample(e){let t=this.ratio,i=e.length*t,s=this.pool.get(i);return s.set(this.filter.filter(e)),s}getDelay(){return this.filter.getDelay()}clone(){let e=new r(this.ratio,new Float32Array(this.ratio));return e.filter=this.filter.clone(),e}},ts=class r{upRatio;downRatio;constructor(e,t,i){if(this.upRatio=e,this.downRatio=t,e!=Math.floor(e))throw new $e(`Non-integer upsample ratio: ${e}`,me.DemodulationError);if(t!=Math.floor(t))throw new $e(`Non-integer downsample ratio: ${t}`,me.DemodulationError);this.filter=new Xt(i,e),this.pool=new P(2),this.residual=0}filter;pool;residual;resample(e){let t=this.upRatio,i=this.downRatio,s=(i-this.residual)%i,n=e.length*t,o=Math.floor((this.residual+n-1)/i)-Math.floor((this.residual-1)/i),a=this.pool.get(o);return a.set(this.filter.filterWithStride(e,o,i,s)),this.residual=(this.residual+n)%i,a}getDelay(){return this.filter.getDelay()/this.downRatio}clone(){let e=new r(this.upRatio,this.downRatio,new Float32Array(this.upRatio));return e.filter=this.filter.clone(),e}},is=class r{constructor(e){this.resampleI=e.clone(),this.resampleQ=e.clone()}resampleI;resampleQ;resample(e,t){return[this.resampleI.resample(e),this.resampleQ.resample(t)]}getDelay(){return this.resampleI.getDelay()}clone(){return new r(this.resampleI)}};function rs(r,e,t){if(r>e&&r%e==0){let u=r/e,g=t?.lowPassFrequency||e/2,f=t?.legacyTaps?t?.legacyTaps:(t?.taps||41)*u,k=t?.gain,V=t?.kernel||O(r,g,f,k);return new Ji(r/e,V)}if(r<e&&e%r==0){let u=e/r,g=t?.lowPassFrequency||r/2,f=t?.legacyTaps?Math.round(t?.legacyTaps*e/r):t?.taps||41,k=t?.gain,V=t?.kernel||O(e,g,f,k);return new es(u,V)}let i=ro(r,e),s=e/i,n=r/i,o=r*e/i,a=t?.lowPassFrequency||Math.min(r,e)/2,h=t?.legacyTaps?Math.round(t?.legacyTaps*e/i):(t?.taps||41)*n,c=t?.gain,d=t?.kernel||O(o,a,h,c);return new ts(s,n,d)}function ge(r,e,t){return new is(rs(r,e,t))}function ro(r,e){for(r<e&&([r,e]=[e,r]);e!=0;)[r,e]=[e,r%e];return r}function no(r,e){let t=Math.floor(r.length/2);if(r.length%e!=0){let n=e*Math.ceil(r.length/e),o=new Float32Array(n);o.subarray(n-r.length,n).set(r),r=o}let i=r.length/e,s=[];for(let n=0;n<e;++n){let o=new Float32Array(i);for(let a=0;a<i;++a)o[a]=r[(a+1)*e-n-1]*e;s[n]=o}return{delay:t,coefs:s}}var ss=class r extends tt{coefs;constructor(e){super(e.length-1,Math.floor(e.length/2)),this.coefs=e,this.convolver.setCoefs(e)}setCoefficients(e){this.convolver.setCoefs(e);let t=this.curSamples;this.coefs=e,this.offset=this.coefs.length-1,this.delay=Math.floor(this.coefs.length/2),this.curSamples=this.pool.get(this.offset),this.loadSamples(t)}clone(){return new r(this.coefs)}getDelay(){return this.delay}filter(e,t,i,s){return this.loadSamples(e),this.convolver.convolveWithStride(this.curSamples,t,i,s)}},Xt=class r extends tt{kernel;ratio;constructor(e,t){let{delay:i,coefs:s}=no(e,t);super(s[0].length-1,i),this.kernel=e,this.ratio=t,this.convolver.setCoefArray(s)}clone(){return new r(this.kernel,this.ratio)}filter(e){return this.loadSamples(e),this.convolver.convolveExpanding(this.curSamples,e.length,this.ratio)}filterWithStride(e,t,i,s){return this.loadSamples(e),this.convolver.convolveExpandingWithStride(this.curSamples,t,i,s)}};var Yt=class{outRate;mode;constructor(e,t,i,s){this.outRate=t,this.mode=i;let n=s?.downsamplerTaps||151;this.rfTaps=s?.rfTaps||151,this.shifter=new Z(e),this.downsampler=ge(e,t,{legacyTaps:n});let o=O(t,this.mode.bandwidth/2,this.rfTaps);this.filter=s?.useFftFilter?new fe(o):new pe(o),this.demodulator=new Qt(t),this.outPool=new P(1)}rfTaps;shifter;downsampler;filter;demodulator;outPool;getMode(){return this.mode}setMode(e){this.mode=e;let t=O(this.outRate,e.bandwidth/2,this.rfTaps);this.filter.setCoefficients(t)}demodulate(e,t,i){this.shifter.inPlace(e,t,-i);let[s,n]=this.downsampler.resample(e,t),o=Q(s,n);this.filter.inPlace(s,n);let a=Q(s,n)*this.outRate/this.mode.bandwidth;this.demodulator.demodulate(s,n,s);let h=this.outPool.get(s.length);return h.set(s),{left:s,right:h,stereo:!1,snr:a/o}}},Kt=class extends se{constructor(e){super(e)}create(){return{scheme:"AM",bandwidth:15e3,squelch:0}}hasBandwidth(){return!0}getBandwidth(){return this.mode.bandwidth}setBandwidth(e){return this.mode={...this.mode,bandwidth:Math.max(250,Math.min(e,3e4))},this}hasSquelch(){return!0}getSquelch(){return this.mode.squelch}setSquelch(e){return this.mode={...this.mode,squelch:Math.max(0,Math.min(e,6))},this}};var Jt=class{outRate;mode;constructor(e,t,i,s){this.outRate=t,this.mode=i;let n=s?.downsamplerTaps||151;this.audioTaps=s?.audioTaps||351;let o=s?.toneFrequency||600;this.shifter=new Z(e),this.downsampler=ge(e,t,{legacyTaps:n});let a=O(t,i.bandwidth/2,this.audioTaps);this.filter=s?.useFftFilter?new fe(a):new pe(a),this.toneShifter=new Z(t),this.toneFrequency=o,this.agc=new st(t,10),this.outPool=new P(1)}audioTaps;shifter;downsampler;filter;toneShifter;toneFrequency;agc;outPool;getMode(){return this.mode}setMode(e){this.mode=e;let t=O(this.outRate,e.bandwidth/2,this.audioTaps);this.filter.setCoefficients(t)}demodulate(e,t,i){this.shifter.inPlace(e,t,-i);let[s,n]=this.downsampler.resample(e,t),o=Q(s,n);this.filter.inPlace(s,n);let a=Q(s,n)*this.outRate/this.mode.bandwidth;this.toneShifter.inPlace(s,n,this.toneFrequency),this.agc.inPlace(s);let h=this.outPool.get(s.length);return h.set(s),{left:s,right:h,stereo:!1,snr:a/o}}},ei=class extends se{constructor(e){super(e)}create(){return{scheme:"CW",bandwidth:50}}hasBandwidth(){return!0}getBandwidth(){return this.mode.bandwidth}setBandwidth(e){return this.mode={...this.mode,bandwidth:Math.max(5,Math.min(e,1e3))},this}};var ti=class{outRate;mode;constructor(e,t,i,s){this.outRate=t,this.mode=i;let n=s?.downsamplerTaps||151;this.rfTaps=s?.rfTaps||151,this.shifter=new Z(e),this.downsampler=ge(e,t,{legacyTaps:n});let o=O(t,i.maxF,this.rfTaps);this.filter=s?.useFftFilter?new fe(o):new pe(o),this.demodulator=new rt(i.maxF/t),this.outPool=new P(1)}rfTaps;shifter;downsampler;filter;demodulator;outPool;getMode(){return this.mode}setMode(e){this.mode=e;let t=O(this.outRate,e.maxF,this.rfTaps);this.filter.setCoefficients(t),this.demodulator.setMaxDeviation(e.maxF/this.outRate)}demodulate(e,t,i){this.shifter.inPlace(e,t,-i);let[s,n]=this.downsampler.resample(e,t),o=Q(s,n);this.filter.inPlace(s,n);let a=Q(s,n)*this.outRate/(this.mode.maxF*2);this.demodulator.demodulate(s,n,s);let h=this.outPool.get(s.length);return h.set(s),{left:s,right:h,stereo:!1,snr:a/o}}},ii=class extends se{constructor(e){super(e)}create(){return{scheme:"NBFM",maxF:5e3,squelch:0}}hasBandwidth(){return!0}getBandwidth(){return 2*this.mode.maxF}setBandwidth(e){return this.mode={...this.mode,maxF:Math.max(125,Math.min(e/2,15e3))},this}hasSquelch(){return!0}getSquelch(){return this.mode.squelch}setSquelch(e){return this.mode={...this.mode,squelch:Math.max(0,Math.min(e,6))},this}};var Ft=class{outRate;mode;constructor(e,t,i,s){this.outRate=t,this.mode=i;let n=s?.downsamplerTaps||151;this.rfTaps=s?.rfTaps||151;let o=s?.hilbertTaps||151;this.shifter=new Z(e),this.downsampler=ge(e,t,{legacyTaps:n});let a=O(this.outRate,i.bandwidth/2,this.rfTaps);this.filter=s?.useFftFilter?new it(a):new je(a),this.demodulator=new Zt(i.scheme=="USB"?Me.Upper:Me.Lower,o,{useFftFilter:s?.useFftFilter}),this.agc=new st(t,3),this.outPool=new P(1)}rfTaps;shifter;downsampler;filter;demodulator;agc;outPool;getMode(){return this.mode}setMode(e){this.mode=e;let t=O(this.outRate,e.bandwidth/2,this.rfTaps);this.filter.setCoefficients(t),this.demodulator.setSideband(e.scheme=="USB"?Me.Upper:Me.Lower)}demodulate(e,t,i){this.shifter.inPlace(e,t,-i);let[s,n]=this.downsampler.resample(e,t),o=Q(s,n);this.demodulator.demodulate(s,n,s),this.filter.inPlace(s);let a=Q(s,s)*this.outRate/(this.mode.bandwidth*2);this.agc.inPlace(s);let h=this.outPool.get(s.length);return h.set(s),{left:s,right:h,stereo:!1,snr:a/o}}},Dt=class extends se{constructor(e){super(e)}create(e){return{scheme:e,bandwidth:2800,squelch:0}}hasBandwidth(){return!0}getBandwidth(){return this.mode.bandwidth}setBandwidth(e){return this.mode={...this.mode,bandwidth:Math.max(10,Math.min(e,15e3))},this}hasSquelch(){return!0}getSquelch(){return this.mode.squelch}setSquelch(e){return this.mode={...this.mode,squelch:Math.max(0,Math.min(e,6))},this}};var si=class{mode;constructor(e,t,i,s){this.mode=i;let n=Math.min(e,336e3);this.stage1=new ns(e,n,i,s),this.stage2=new os(n,t,i,s)}stage1;stage2;getMode(){return this.mode}setMode(e){this.mode=e,this.stage1.setMode(e),this.stage2.setMode(e)}demodulate(e,t,i){let s=this.stage1.demodulate(e,t,i),n=this.stage2.demodulate(s.left);return n.snr=s.snr,n}},ns=class{outRate;mode;constructor(e,t,i,s){this.outRate=t,this.mode=i;let n=75e3,o=s?.downsamplerTaps||151,a=s?.rfTaps||151;this.shifter=new Z(e),e!=t&&(this.downsampler=ge(e,t,{legacyTaps:o}));let h=O(t,n,a);this.filter=s?.useFftFilter?new fe(h):new pe(h),this.demodulator=new rt(n/t)}shifter;downsampler;filter;demodulator;getMode(){return this.mode}setMode(e){this.mode=e}demodulate(e,t,i){this.shifter.inPlace(e,t,-i);let[s,n]=this.downsampler?this.downsampler.resample(e,t):[e,t],o=Q(s,n);this.filter.inPlace(s,n);let a=Q(s,n)*this.outRate/15e4;return this.demodulator.demodulate(s,n,s),{left:s,right:new Float32Array(s),stereo:!1,snr:a/o}}},os=class{mode;constructor(e,t,i,s){this.mode=i;let n=19e3,o=(s?.deemphasizerTc===void 0?50:s.deemphasizerTc)/1e6,a=s?.audioTaps||41,h=Math.min(15e3,t/2);this.monoSampler=rs(e,t,{lowPassFrequency:h,legacyTaps:a,gain:1/.9}),this.stereoSampler=this.monoSampler.clone(),this.stereoSeparator=new Gt(e,n),this.leftDeemph=new Rt(t,o),this.rightDeemph=new Rt(t,o),this.outPool=new P(2,1024)}monoSampler;stereoSampler;stereoSeparator;leftDeemph;rightDeemph;outPool;getMode(){return this.mode}setMode(e){this.mode=e}demodulate(e){let t=this.monoSampler.resample(e);if(this.mode.stereo){let s=this.stereoSeparator.separate(e);if(s.found){let n=this.stereoSampler.resample(s.diff),o=this.outPool.get(t.length),a=t;for(let h=0;h<n.length;++h)o[h]=t[h]-n[h],a[h]=t[h]+n[h];return this.leftDeemph.inPlace(o),this.rightDeemph.inPlace(a),{left:o,right:a,stereo:!0,snr:1}}}this.leftDeemph.inPlace(t);let i=this.outPool.get(t.length);return i.set(t),{left:t,right:i,stereo:!1,snr:1}}},ri=class extends se{constructor(e){super(e)}create(){return{scheme:"WBFM",stereo:!0}}hasStereo(){return!0}getStereo(){return this.mode.stereo}setStereo(e){return this.mode={...this.mode,stereo:e},this}getBandwidth(){return 15e4}};We("WBFM",si,ri);We("NBFM",ti,ii);We("AM",Yt,Kt);We("USB",Ft,Dt);We("LSB",Ft,Dt);We("CW",Jt,ei);var ni=class extends EventTarget{clicksPerSecond;constructor(e){super(),this.clicksPerSecond=e,this.sampleRate=1024e3,this.samplesPerClick=this.getSamplesPerClick(),this.countedSamples=0}sampleRate;samplesPerClick;countedSamples;getSamplesPerClick(){return this.clicksPerSecond===void 0?void 0:Math.floor(this.sampleRate/this.clicksPerSecond)}setSampleRate(e){this.sampleRate=e,this.samplesPerClick=this.getSamplesPerClick()}receiveSamples(e){this.countedSamples+=e.I.length,!(this.samplesPerClick===void 0||this.samplesPerClick>this.countedSamples)&&(this.countedSamples%=this.samplesPerClick,this.dispatchEvent(new as))}addEventListener(e,t,i){super.addEventListener(e,t,i)}},as=class extends Event{constructor(){super("sample-click")}};var oi=class{constructor(e){e===void 0?e=2048:e=Math.max(32,Math.min(131072,e)),this.I=new re(131072),this.Q=new re(131072),this.fft=Te.ofLength(e),this.window=ji(this.fft.length),this.copy=new oe(4,this.fft.length),this.lastOutput=new Float32Array(this.fft.length),this.dirty=!0}I;Q;lastFrequency;fft;window;copy;lastOutput;dirty;set size(e){this.fft=Te.ofLength(e),this.window=ji(this.fft.length),this.lastOutput=new Float32Array(this.fft.length),this.dirty=!0}get size(){return this.fft.length}setSampleRate(e){}receiveSamples(e){this.I.store(e.I),this.Q.store(e.Q),this.lastFrequency=e.frequency,this.dirty=!0}frequency(){return this.lastFrequency}getSpectrum(e){if(this.dirty){let[t,i]=this.copy.get(this.fft.length);this.I.copyTo(t),this.Q.copyTo(i);for(let n=0;n<this.fft.length;++n)t[n]*=this.window[n],i[n]*=this.window[n];let s=this.fft.transform(t,i);this.lastOutput.fill(-1/0);for(let n=0;n<this.lastOutput.length;++n)this.lastOutput[n]=20*Math.log10(Math.hypot(s[0][n],s[1][n]));this.dirty=!1}e.set(this.lastOutput.subarray(0,e.length))}};var $=class extends Error{constructor(e,t,i){super(e,i!==void 0?i:typeof t=="object"?t:void 0),typeof t=="number"&&(this.type=t,this.name=`RadioError.${v[t]}`)}type},v;(function(r){r[r.NoUsbSupport=0]="NoUsbSupport",r[r.NoDeviceSelected=1]="NoDeviceSelected",r[r.UnsupportedDevice=2]="UnsupportedDevice",r[r.UsbTransferError=3]="UsbTransferError",r[r.TunerError=4]="TunerError"})(v||(v={}));var ai=class{constructor(){this.promise=Promise.resolve()}promise;async run(e){return this.promise=this.promise.then(()=>e()),this.promise}};var Re=class extends CustomEvent{constructor(e){super("radio",{detail:e})}},be;(function(r){r[r.OFF=0]="OFF",r[r.PLAYING=1]="PLAYING"})(be||(be={}));var hi=class extends EventTarget{sourceProvider;sampleReceiver;options;constructor(e,t,i){super(),this.sourceProvider=e,this.sampleReceiver=t,this.options=i,this.sampleRate=1024e3,this.state=be.OFF,this.frequency=885e5,this.parameterValues=new Map,this.singleThread=new ai}sampleRate;state;frequency;parameterValues;singleThread;transfers;source;async start(){return this.singleThread.run(async()=>{if(this.state==be.OFF)try{this.source=await this.sourceProvider.get(),this.sampleRate=await this.source.setSampleRate(this.sampleRate),this.frequency=await this.source.setCenterFrequency(this.frequency);for(let[e,t]of this.parameterValues.entries())await this.source.setParameter(e,t);await this.source.startReceiving(),this.transfers=new hs(this.source,this.sampleReceiver,this,this.sampleRate,this.options),this.transfers.startStream(),this.state=be.PLAYING,this.dispatchEvent(new Re({type:"started"}))}catch(e){this.dispatchEvent(new Re({type:"error",exception:e}))}})}async stop(){return this.singleThread.run(async()=>{if(this.state==be.PLAYING)try{await this.transfers.stopStream(),await this.source.close(),this.state=be.OFF,this.dispatchEvent(new Re({type:"stopped"}))}catch(e){this.dispatchEvent(new Re({type:"error",exception:e}))}})}isPlaying(){return this.state!=be.OFF}async setFrequency(e){return this.singleThread.run(async()=>{if(this.state==be.OFF)this.frequency=e;else if(this.frequency!=e)try{this.frequency=await this.source.setCenterFrequency(e)}catch(t){this.dispatchEvent(new Re({type:"error",exception:t}))}})}getFrequency(){return this.frequency}async setSampleRate(e){this.sampleRate=e}getSampleRate(){return this.sampleRate}async setParameter(e,t){return this.singleThread.run(async()=>{if(this.state==be.OFF)this.parameterValues.set(e,t);else try{this.parameterValues.set(e,await this.source.setParameter(e,t))}catch(i){this.dispatchEvent(new Re({type:"error",exception:i}))}})}getParameter(e){return this.parameterValues.get(e)}onReceiveSamples(e){}addEventListener(e,t,i){super.addEventListener(e,t,i)}},hs=class r{source;sampleReceiver;radio;sampleRate;static DEFAULT_BUFS_PER_SEC=20;constructor(e,t,i,s,n){this.source=e,this.sampleReceiver=t,this.radio=i,this.sampleRate=s;let o=n?.buffersPerSecond;(o===void 0||o<=0)&&(o=r.DEFAULT_BUFS_PER_SEC),this.samplesPerBuf=512*Math.ceil(s/o/512),this.buffersWanted=0,this.buffersRunning=0,this.stopCallback=r.nilCallback}samplesPerBuf;buffersWanted;buffersRunning;stopCallback;static PARALLEL_BUFFERS=2;async startStream(){for(this.sampleReceiver.setSampleRate(this.sampleRate),await this.source.startReceiving(),this.buffersWanted=r.PARALLEL_BUFFERS;this.buffersRunning<this.buffersWanted;)++this.buffersRunning,this.readStream()}async stopStream(){if(this.buffersRunning==0&&this.buffersWanted==0)return;let e=new Promise(t=>{this.stopCallback=t});return this.buffersWanted=0,e}async readStream(){try{for(;this.buffersRunning<=this.buffersWanted;){let e=await this.source.readSamples(this.samplesPerBuf);this.radio.onReceiveSamples(e),this.sampleReceiver.receiveSamples(e)}}catch(e){let t=new $e("Sample transfer was interrupted. Did you unplug your device?",me.TransferError,{cause:e}),i=new Re({type:"error",exception:t});this.radio.dispatchEvent(i)}--this.buffersRunning,this.buffersRunning==0&&(this.stopCallback(),this.stopCallback=r.nilCallback)}static nilCallback(){}};var li=class r{receivers;static of(e,...t){let i=[];e instanceof r?i.push(...e.receivers):i.push(e);for(let s of t)s instanceof r?i.push(...s.receivers):i.push(s);return i.length==1?i[0]:new r(i)}constructor(e){this.receivers=e}setSampleRate(e){for(let t of this.receivers)t.setSampleRate(e)}receiveSamples(e){for(let t of this.receivers)t.receiveSamples(e)}};var N;(function(r){r[r.Off=0]="Off",r[r.I=1]="I",r[r.Q=2]="Q"})(N||(N={}));var ls=class extends CustomEvent{constructor(e){super("radio",{detail:e})}},ci=class extends hi{constructor(e,t,i){super(e,t,i),this.directSampling=!1,this.setFrequencyCorrection(0),this.setGain(null),this.setFrequency(885e5),this.setDirectSamplingMethod(N.Off),this.enableBiasTee(!1)}directSampling;async setFrequencyCorrection(e){return this.setParameter("frequency_correction",e)}getFrequencyCorrection(){return this.getParameter("frequency_correction")}async setGain(e){return this.setParameter("gain",e)}getGain(){return this.getParameter("gain")}async setDirectSamplingMethod(e){return this.setParameter("direct_sampling_method",e)}getDirectSamplingMethod(){return this.getParameter("direct_sampling_method")}async enableBiasTee(e){return this.setParameter("bias_tee",e)}isBiasTeeEnabled(){return this.getParameter("bias_tee")}onReceiveSamples(e){let t=e.data?.directSampling||!1;t!=this.directSampling&&(this.directSampling=t,this.dispatchEvent(new ls({type:"directSampling",active:this.directSampling})))}addEventListener(e,t,i){super.addEventListener(e,t,i)}};var di=class{constructor(e){this.pool=new oe(4,e)}pool;convert(e){let t=new Uint8Array(e),i=t.length/2,s=this.pool.get(i),n=s[0],o=s[1];for(let a=0;a<i;++a)n[a]=t[2*a]/128-.995,o[a]=t[2*a+1]/128-.995;return s}};var ui=[[0,8,2,223],[50,8,2,190],[55,8,2,139],[60,8,2,123],[65,8,2,105],[70,8,2,88],[75,0,2,68],[90,0,2,52],[110,0,2,36],[140,0,2,20],[180,0,2,19],[250,0,2,17],[280,0,2,0],[310,0,65,0],[588,0,64,0]],Ae=class r{com;i2c;muxCfgs;vcoPowerRef;static XTAL_FREQ=288e5;static REGISTERS=[131,50,117,192,64,214,108,245,99,117,104,108,131,128,0,15,0,192,48,72,204,96,0,84,174,74,192];static BIT_REVS=[0,8,4,12,2,10,6,14,1,9,5,13,3,11,7,15];static IF_FREQ=357e4;xtalFreq;hasPllLock;shadowRegs;static async check(e,t){await e.openI2C();let i=!1;try{i=await e.getI2CReg(t,0)==105}catch{}return await e.closeI2C(),i}constructor(e,t,i,s){this.com=e,this.i2c=t,this.muxCfgs=i,this.vcoPowerRef=s,this.xtalFreq=r.XTAL_FREQ,this.hasPllLock=!1,this.shadowRegs=new Uint8Array}async setFrequency(e){return await this._setMux(e+r.IF_FREQ),await this._setPll(e+r.IF_FREQ)-r.IF_FREQ}async open(){await this.com.setDemodReg(1,177,26,1),await this.com.setDemodReg(0,8,77,1),await this.com.setDemodReg(1,21,1,1),await this.com.openI2C(),this.shadowRegs=new Uint8Array(r.REGISTERS);for(let e=0;e<this.shadowRegs.length;++e)await this.com.setI2CReg(this.i2c,e+5,this.shadowRegs[e]);await this._initElectronics(),await this.com.closeI2C()}async close(){await this._writeRegMask(6,177,255),await this._writeRegMask(5,179,255),await this._writeRegMask(7,58,255),await this._writeRegMask(8,64,255),await this._writeRegMask(9,192,255),await this._writeRegMask(10,58,255),await this._writeRegMask(12,53,255),await this._writeRegMask(15,104,255),await this._writeRegMask(17,3,255),await this._writeRegMask(23,244,255),await this._writeRegMask(25,12,255)}async setAutoGain(){await this._writeRegMask(5,0,16),await this._writeRegMask(7,16,16),await this._writeRegMask(12,11,159)}async setManualGain(e){let t=Math.floor(e/3.5),i=e-3.5*t>=2.3?1:0;t<0&&(t=0),t>15&&(t=15),t==15&&(i=0);let s=t+i,n=t;await this._writeRegMask(5,16,16),await this._writeRegMask(7,0,16),await this._writeRegMask(12,8,159),await this._writeRegMask(5,s,15),await this._writeRegMask(7,n,15)}setXtalFrequency(e){this.xtalFreq=e}getIntermediateFrequency(){return r.IF_FREQ}getMinimumFrequency(){return r.XTAL_FREQ}async _calibrateFilter(){let e=!0;for(;;){if(await this._writeRegMask(11,96,96),await this._writeRegMask(15,4,4),await this._writeRegMask(16,0,3),await this._setPll(56e6),!this.hasPllLock)throw new $("PLL not locked -- cannot tune to the selected frequency.",v.TunerError);await this._writeRegMask(11,16,16),await this._writeRegMask(11,0,16),await this._writeRegMask(15,0,4);let t=await this._readRegBuffer(0,5),s=new Uint8Array(t)[4]&15;if(s==15&&(s=0),s==0||!e)return s;e=!1}}async _setMux(e){let t=e/1e6,i;for(i=0;i<this.muxCfgs.length-1&&!(t<this.muxCfgs[i+1][0]);++i);let s=this.muxCfgs[i];await this._writeRegMask(23,s[1],8),await this._writeRegMask(26,s[2],195),await this._writeRegMask(27,s[3],255),await this._writeRegMask(16,0,11),await this._writeRegMask(8,0,63),await this._writeRegMask(9,0,63)}async _setPll(e){let t=Math.floor(this.xtalFreq);await this._writeRegMask(16,0,16),await this._writeRegMask(26,0,12),await this._writeRegMask(18,128,224);let i=Math.min(6,Math.floor(Math.log(177e7/e)/Math.LN2)),s=1<<i+1,n=await this._readRegBuffer(0,5),a=(new Uint8Array(n)[4]&48)>>4;a>this.vcoPowerRef?--i:a<this.vcoPowerRef&&++i,await this._writeRegMask(16,i<<5,224);let h=e*s,c=Math.floor(h/(2*t)),d=h%(2*t);if(c>63)return this.hasPllLock=!1,0;let u=Math.floor((c-13)/4),g=(c-13)%4;await this._writeRegMask(20,u+(g<<6),255),await this._writeRegMask(18,d==0?8:0,8);let f=Math.min(65535,Math.floor(32768*d/t));return await this._writeRegMask(22,f>>8,255),await this._writeRegMask(21,f&255,255),await this._getPllLock(),await this._writeRegMask(26,8,8),2*t*(c+f/65536)/s}async _getPllLock(){let e=!0;for(;;){let t=await this._readRegBuffer(0,3);if(new Uint8Array(t)[2]&64){this.hasPllLock=!0;return}if(!e){this.hasPllLock=!0;return}await this._writeRegMask(18,96,224),e=!1}}async _initElectronics(){await this._writeRegMask(12,0,15),await this._writeRegMask(19,49,63),await this._writeRegMask(29,0,56);let e=await this._calibrateFilter();await this._writeRegMask(10,16|e,31),await this._writeRegMask(11,107,239),await this._writeRegMask(7,0,128),await this._writeRegMask(6,16,48),await this._writeRegMask(30,64,96),await this._writeRegMask(5,0,128),await this._writeRegMask(31,0,128),await this._writeRegMask(15,0,128),await this._writeRegMask(25,96,96),await this._writeRegMask(29,229,199),await this._writeRegMask(28,36,248),await this._writeRegMask(13,83,255),await this._writeRegMask(14,117,255),await this._writeRegMask(5,0,96),await this._writeRegMask(6,0,8),await this._writeRegMask(17,56,8),await this._writeRegMask(23,48,48),await this._writeRegMask(10,64,96),await this._writeRegMask(29,0,56),await this._writeRegMask(28,0,4),await this._writeRegMask(6,0,64),await this._writeRegMask(26,48,48),await this._writeRegMask(29,24,56),await this._writeRegMask(28,36,4),await this._writeRegMask(30,13,31),await this._writeRegMask(26,32,48)}async _readRegBuffer(e,t){let i=await this.com.getI2CRegBuffer(this.i2c,e,t),s=new Uint8Array(i);for(let n=0;n<s.length;++n){let o=s[n];s[n]=r.BIT_REVS[o&15]<<4|r.BIT_REVS[o>>4]}return s.buffer}async _writeRegMask(e,t,i){let n=this.shadowRegs[e-5]&~i|t&i;this.shadowRegs[e-5]=n,await this.com.setI2CReg(this.i2c,e,n)}};var pi=class r extends Ae{static async maybeInit(e){if(!await Ae.check(e,52))return null;let i=new r(e);return await i.open(),i}constructor(e){super(e,52,ui,2)}};var fi=class r extends Ae{isRtlSdrBlogV4;input;static async maybeInit(e){if(!Ae.check(e,116))return null;let{manufacturer:i,model:s}=e.getBranding(),n=i=="RTLSDRBlog"&&s=="Blog V4",o=new r(e,n);return await o.open(),o}constructor(e,t){super(e,116,t?oo:ui,1),this.isRtlSdrBlogV4=t,this.input=0}async setFrequency(e){let t=0;this.isRtlSdrBlogV4&&e<288e5&&(t=288e5);let i=await super.setFrequency(e+t);if(this.isRtlSdrBlogV4){let s=e<=288e5?2:e<25e7?1:0;this.input!=s&&(this.input=s,s==0?(await this._writeRegMask(6,0,8),await this._writeRegMask(5,0,96)):s==1?(await this._writeRegMask(6,0,8),await this._writeRegMask(5,96,96)):(await this._writeRegMask(6,8,8),await this._writeRegMask(5,32,96)),await this.com.setGpioOutput(5),await this.com.setGpioBit(5,s==2?0:1))}else{let s=e>345e6?0:1;this.input!=s&&(this.input=s,await this._writeRegMask(5,s==0?0:96,96))}return i-t}getMinimumFrequency(){return this.isRtlSdrBlogV4?0:super.getMinimumFrequency()}},oo=[[0,0,2,223],[2.2,8,2,223],[50,8,2,190],[55,8,2,139],[60,8,2,123],[65,8,2,105],[70,8,2,88],[75,8,2,68],[85,0,2,68],[90,0,2,52],[110,0,2,36],[112,8,2,36],[140,8,2,20],[172,0,2,20],[180,0,2,19],[242,8,2,19],[250,8,2,17],[280,8,2,0],[310,8,65,0],[588,8,64,0]];var mi=class r{constructor(e){this.device=e}device;static WRITE_FLAG=16;async claimInterface(){try{await this.device.claimInterface(0)}catch(e){throw new $("Could not connect to the RTL-SDR stick. Are you using it in another application?",v.UsbTransferError,{cause:e})}}async releaseInterface(){await this.device.releaseInterface(0)}getBranding(){return{manufacturer:this.device.manufacturerName,model:this.device.productName}}async setUsbReg(e,t,i){await this._setReg(256,e,t,i)}async setSysReg(e,t){await this._setReg(512,e,t,1)}async getSysReg(e){return this._getReg(512,e,1)}async setDemodReg(e,t,i,s){return await this._setRegBuffer(e,t<<8|32,this._numberToBuffer(i,s,!0)),this._getReg(10,288,1)}async getI2CReg(e,t){return await this._setRegBuffer(1536,e,new Uint8Array([t]).buffer),this._getReg(1536,e,1)}async setI2CReg(e,t,i){await this._setRegBuffer(1536,e,new Uint8Array([t,i]).buffer)}async getI2CRegBuffer(e,t,i){return await this._setRegBuffer(1536,e,new Uint8Array([t]).buffer),this._getRegBuffer(1536,e,i)}async setGpioOutput(e){e=1<<e;let t=await this.getSysReg(12292);await this.setSysReg(12292,t&~e),t=await this.getSysReg(12291),await this.setSysReg(12291,t|e)}async setGpioBit(e,t){e=1<<e;let i=await this.getSysReg(12289);i=t?i|e:i&~e,await this.setSysReg(12289,i)}async getSamples(e){let t=await this.device.transferIn(1,e);if(t.status=="ok")return t.data.buffer;if(t.status=="stall")return await this.device.clearHalt("in",1),new ArrayBuffer(e);throw new $(`USB bulk read failed length 0x${e.toString(16)} status=${t.status}`,v.UsbTransferError)}async openI2C(){await this.setDemodReg(1,1,24,1)}async closeI2C(){await this.setDemodReg(1,1,16,1)}async close(){await this.device.close()}async _setReg(e,t,i,s){try{await this._writeCtrlMsg(t,e|r.WRITE_FLAG,this._numberToBuffer(i,s))}catch(n){throw new $(`setReg failed block=0x${e.toString(16)} reg=${t.toString(16)} value=${i.toString(16)} length=${s}`,v.UsbTransferError,{cause:n})}}async _getReg(e,t,i){try{return this._bufferToNumber(await this._readCtrlMsg(t,e,i))}catch(s){throw new $(`getReg failed block=0x${e.toString(16)} reg=${t.toString(16)} length=${i}`,v.UsbTransferError,{cause:s})}}async _setRegBuffer(e,t,i){try{await this._writeCtrlMsg(t,e|r.WRITE_FLAG,i)}catch(s){throw new $(`setRegBuffer failed block=0x${e.toString(16)} reg=${t.toString(16)}`,v.UsbTransferError,{cause:s})}}async _getRegBuffer(e,t,i){try{return this._readCtrlMsg(t,e,i)}catch(s){throw new $(`getRegBuffer failed block=0x${e.toString(16)} reg=${t.toString(16)} length=${i}`,v.UsbTransferError,{cause:s})}}_bufferToNumber(e){let t=e.byteLength,i=new DataView(e);if(t==0)return 0;if(t==1)return i.getUint8(0);if(t==2)return i.getUint16(0,!0);if(t==4)return i.getUint32(0,!0);throw new $(`Cannot parse ${t}-byte number`,v.UsbTransferError)}_numberToBuffer(e,t,i){let s=new ArrayBuffer(t),n=new DataView(s);if(t==1)n.setUint8(0,e);else if(t==2)n.setUint16(0,e,!i);else if(t==4)n.setUint32(0,e,!i);else throw new $(`Cannot write ${t}-byte number`,v.UsbTransferError);return s}async _readCtrlMsg(e,t,i){let s={requestType:"vendor",recipient:"device",request:0,value:e,index:t},n=await this.device.controlTransferIn(s,Math.max(8,i));if(n.status=="ok")return n.data.buffer.slice(0,i);throw new $(`USB read failed value=0x${e.toString(16)} index=0x${t.toString(16)} status=${n.status}`,v.UsbTransferError)}async _writeCtrlMsg(e,t,i){let s={requestType:"vendor",recipient:"device",request:0,value:e,index:t},n=await this.device.controlTransferOut(s,i);if(n.status!="ok")throw new $(`USB write failed value=0x${e.toString(16)} index=0x${t.toString(16)} status=${n.status}`,v.UsbTransferError)}};var ao=[{vendorId:3034,productId:10290},{vendorId:3034,productId:10296}],gi=class{constructor(e){this.webusb=e?.webusb||navigator.usb,this.device=void 0}webusb;device;async get(){return this.device===void 0&&(this.device=await this.getDevice()),await this.device.open(),cs.open(this.device)}async getDevice(){if(this.webusb===void 0)throw new $("This browser does not support the WebUSB API",v.NoUsbSupport);try{return this.webusb.requestDevice({filters:ao})}catch(e){throw new $("No device was selected",v.NoDeviceSelected,{cause:e})}}},cs=class r{com;tuner;static XTAL_FREQ=288e5;static BYTES_PER_SAMPLE=2;constructor(e,t){this.com=e,this.tuner=t,this.centerFrequency=0,this.ppm=0,this.gain=null,this.directSamplingMethod=N.Off,this.directSampling=N.Off,this.biasTeeEnabled=!1}centerFrequency;ppm;gain;directSamplingMethod;directSampling;biasTeeEnabled;static async open(e){let t=new mi(e);await t.claimInterface(),await r._init(t);let i=await r._findTuner(t),s=new r(t,i);return await s.setGain(s.gain),await s.setFrequencyCorrection(s.ppm),s}static async _init(e){await e.setUsbReg(8192,9,1),await e.setUsbReg(8536,512,2),await e.setUsbReg(8520,528,2),await e.setSysReg(12299,34),await e.setSysReg(12288,232),await e.setDemodReg(1,1,20,1),await e.setDemodReg(1,1,16,1),await e.setDemodReg(1,21,0,1),await e.setDemodReg(1,22,0,1),await e.setDemodReg(1,23,0,1),await e.setDemodReg(1,24,0,1),await e.setDemodReg(1,25,0,1),await e.setDemodReg(1,26,0,1),await e.setDemodReg(1,27,0,1),await e.setDemodReg(1,28,202,1),await e.setDemodReg(1,29,220,1),await e.setDemodReg(1,30,215,1),await e.setDemodReg(1,31,216,1),await e.setDemodReg(1,32,224,1),await e.setDemodReg(1,33,242,1),await e.setDemodReg(1,34,14,1),await e.setDemodReg(1,35,53,1),await e.setDemodReg(1,36,6,1),await e.setDemodReg(1,37,80,1),await e.setDemodReg(1,38,156,1),await e.setDemodReg(1,39,13,1),await e.setDemodReg(1,40,113,1),await e.setDemodReg(1,41,17,1),await e.setDemodReg(1,42,20,1),await e.setDemodReg(1,43,113,1),await e.setDemodReg(1,44,116,1),await e.setDemodReg(1,45,25,1),await e.setDemodReg(1,46,65,1),await e.setDemodReg(1,47,165,1),await e.setDemodReg(0,25,5,1),await e.setDemodReg(1,147,240,1),await e.setDemodReg(1,148,15,1),await e.setDemodReg(1,17,0,1),await e.setDemodReg(1,4,0,1),await e.setDemodReg(0,97,96,1),await e.setDemodReg(0,6,128,1),await e.setDemodReg(1,177,27,1),await e.setDemodReg(0,13,131,1)}static async _findTuner(e){let t=await pi.maybeInit(e);if(t===null&&(t=await fi.maybeInit(e)),t===null)throw await e.releaseInterface(),new $("Sorry, your USB dongle has an unsupported tuner chip.",v.UnsupportedDevice);return t}async setSampleRate(e){let t=Math.floor(this._getXtalFrequency()*4194304/e);t&=268435452;let i=Math.floor(this._getXtalFrequency()*(1<<22)/t);return await this.com.setDemodReg(1,159,t>>16&65535,2),await this.com.setDemodReg(1,161,t&65535,2),await this._resetDemodulator(),i}async setFrequencyCorrection(e){this.ppm=e;let t=-1*Math.floor(this.ppm*(1<<24)/1e6);await this.com.setDemodReg(1,62,t>>8&63,1),await this.com.setDemodReg(1,63,t&255,1);let i=this._getXtalFrequency();this.tuner.setXtalFrequency(i);let s=this.tuner.getIntermediateFrequency();s!=0&&await this._setIfFrequency(s),this.centerFrequency!=0&&await this.setCenterFrequency(this.centerFrequency)}async _setIfFrequency(e){let t=this._getXtalFrequency(),i=-1*Math.floor(e*(1<<22)/t);return await this.com.setDemodReg(1,25,i>>16&63,1),await this.com.setDemodReg(1,26,i>>8&255,1),await this.com.setDemodReg(1,27,i&255,1),Math.floor(-1*i*t/(1<<22))}getFrequencyCorrection(){return this.ppm}async setGain(e){this.gain=e,await this.com.openI2C(),this.directSampling?this._enableRtlAgc(e==null):this.gain===null?await this.tuner.setAutoGain():await this.tuner.setManualGain(this.gain),await this.com.closeI2C()}getGain(){return this.gain}async enableBiasTee(e){this.biasTeeEnabled=e,await this.com.setGpioOutput(0),await this.com.setGpioBit(0,e?1:0)}isBiasTeeEnabled(){return this.biasTeeEnabled}async _enableRtlAgc(e){await this.com.setDemodReg(0,25,e?37:5,1)}_getXtalFrequency(){return Math.floor(r.XTAL_FREQ*(1+this.ppm/1e6))}async _resetDemodulator(){await this.com.setDemodReg(1,1,20,1),await this.com.setDemodReg(1,1,16,1)}async setCenterFrequency(e){await this._maybeSetDirectSampling(e);let t;return this.directSampling?t=this._setIfFrequency(e):(await this.com.openI2C(),t=await this.tuner.setFrequency(e),await this.com.closeI2C()),this.centerFrequency=e,t}async setDirectSamplingMethod(e){this.directSamplingMethod!=e&&(this.directSamplingMethod=e,this.centerFrequency!=0&&await this.setCenterFrequency(this.centerFrequency))}getDirectSamplingMethod(){return this.directSamplingMethod}async _maybeSetDirectSampling(e){let i=e<this.tuner.getMinimumFrequency()?this.directSamplingMethod:N.Off;if(this.directSampling==i)return;let s=this.directSampling==N.Off,n=i!=N.Off;if(this.directSampling=i,n){s&&(await this.com.openI2C(),await this.tuner.close(),await this.com.closeI2C()),await this.com.setDemodReg(1,177,26,1),await this.com.setDemodReg(1,21,0,1);let o=i==N.I?128:144;await this.com.setDemodReg(0,6,o,1),await this._enableRtlAgc(!0)}else{await this.com.openI2C(),await this.tuner.open(),await this.com.closeI2C();let o=this.tuner.getIntermediateFrequency();o!=0&&await this._setIfFrequency(o),await this.com.setDemodReg(1,21,1,1),await this.com.setDemodReg(0,6,128,1),await this._enableRtlAgc(!1),await this.setGain(this.getGain())}}async resetBuffer(){await this.com.setUsbReg(8520,528,2),await this.com.setUsbReg(8520,0,2)}async readSamples(e){let t=await this.com.getSamples(e*r.BYTES_PER_SAMPLE),i=this.centerFrequency,s=this.directSampling!=N.Off;return{frequency:i,directSampling:s,data:t}}async close(){await this.com.openI2C(),await this.tuner.close(),await this.com.closeI2C(),await this.com.releaseInterface(),await this.com.close()}};var ds=class{rtl;constructor(e){this.rtl=e,this.converter=new di}converter;setSampleRate(e){return this.rtl.setSampleRate(e)}setCenterFrequency(e){return this.rtl.setCenterFrequency(e)}setParameter(e,t){switch(e){case"bias_tee":return this.rtl.enableBiasTee(t);case"direct_sampling_method":return this.rtl.setDirectSamplingMethod(t);case"frequency_correction":return this.rtl.setFrequencyCorrection(t);case"gain":return this.rtl.setGain(t)}}startReceiving(){return this.rtl.resetBuffer()}async readSamples(e){let t=await this.rtl.readSamples(e),i=this.converter.convert(t.data);return{I:i[0],Q:i[1],frequency:t.frequency,data:{directSampling:t.directSampling}}}close(){return this.rtl.close()}},bi=class{constructor(e){this.provider=e||new gi}provider;async get(){return new ds(await this.provider.get())}};function Cr(){let r=localStorage.getItem("config"),e=Fr();return r!=null&&(e=Dr(e,JSON.parse(r))),new us(e)}var us=class{constructor(e){this.cfg={...Fr,...e}}save(){localStorage.setItem("config",JSON.stringify(this.cfg)),clearTimeout(this.timeout)}get(){return{...this.cfg.v1}}update(e){e(this.cfg.v1),this.scheduleSave()}scheduleSave(){clearTimeout(this.timeout),this.timeout=window.setTimeout(()=>this.save())}};function Fr(){return{v1:{modes:{WBFM:{scheme:"WBFM",stereo:!0},NBFM:{scheme:"NBFM",maxF:5e3,squelch:0},AM:{scheme:"AM",bandwidth:15e3,squelch:0},LSB:{scheme:"LSB",bandwidth:2800,squelch:0},USB:{scheme:"USB",bandwidth:2800,squelch:0},CW:{scheme:"CW",bandwidth:50}},mode:"WBFM",centerFrequency:885e5,tunedFrequency:885e5,tuningStep:1e3,frequencyScale:1e3,gain:null,sampleRate:1024e3,ppm:0,fftSize:2048,fmDeemph:50,biasTee:!1,lowFrequencyMethod:{name:"directSampling",channel:"Q",frequency:1e8,biasTee:!1},performanceTradeoff:"cpu",minDecibels:-90,maxDecibels:-20,presets:{sortColumn:"frequency",list:[]},windows:{controls:{},settings:{},presets:{}}}}}function Dr(r,e){let t=s=>s&&typeof s=="object"&&!Array.isArray(s);if(!t(r)||!t(e))return e;let i={...r};for(let s in e)i[s]=Dr(i[s],e[s]);return i}var ho=[[824e6,849e6,"cellular uplink"],[869e6,894e6,"cellular downlink"]],lo=24e6,co=1766e6,ps=(()=>{let r=new Set([256e3]);for(let e=1024e3;e<=24e5;e+=256e3)r.add(e);for(let e=96e4;e<=24e5;e+=192e3)r.add(e);return[...r].sort((e,t)=>e-t)})(),uo=6*1024*1024,fs=12;function Pr(r,e){if(r<lo||r>co)return`${(r/1e6).toFixed(3)} MHz is outside the tuner's 24-1766 MHz`;let t=r-e/2,i=r+e/2;for(let[s,n,o]of ho)if(t<=n&&i>=s)return`${s/1e6}-${n/1e6} MHz (${o}) is off limits, and this tuning's passband (${(t/1e6).toFixed(3)}-${(i/1e6).toFixed(3)} MHz) touches it`;return null}function nt(r,e,t=!1){let i=new Uint8Array(5),s=new DataView(i.buffer);return i[0]=r,t?s.setInt32(1,e):s.setUint32(1,e>>>0),i}var ms=class{constructor(){this.freq=1e8;this.rate=1024e3;this.gain=null;this.ppm=0;this.ws=null;this.opening=null;this.chunks=[];this.queued=0;this.headerLeft=fs;this.waiters=[];this.closing=!1;this.reconnects=0}async setSampleRate(e){if(!ps.includes(e)){let i=ps[ps.length-1]/1e6;throw new $(`${e/1e6} MS/s is not available over the network; pick a rate up to ${i} MS/s in Settings.`,v.TunerError)}let t=Pr(this.freq,e);if(t)throw new $(t,v.TunerError);return this.rate=e,this.send(nt(2,e)),this.drop(),e}async setFrequencyCorrection(e){this.ppm=Math.max(-200,Math.min(200,Math.round(e))),this.send(nt(5,this.ppm,!0))}getFrequencyCorrection(){return this.ppm}async setGain(e){this.gain=e,e===null?this.send(nt(3,0)):(this.send(nt(3,1)),this.send(nt(4,Math.max(0,Math.min(500,Math.round(e*10))))))}getGain(){return this.gain}async setCenterFrequency(e){let t=Pr(e,this.rate);if(t)throw new $(t,v.TunerError);return this.freq=Math.round(e),this.send(nt(1,this.freq)),this.drop(),this.freq}async setDirectSamplingMethod(e){}getDirectSamplingMethod(){return N.Off}async enableBiasTee(e){if(e)throw new $("The bias tee stays off on the hermes-1 radio (it would power the antenna port).",v.TunerError)}isBiasTeeEnabled(){return!1}async resetBuffer(){this.drop();for(let e=0;;e++){if(this.ws)return;try{await this.open();return}catch(t){if(this.opening=null,e>=6||!/busy/i.test(String(t.message)))throw t;await new Promise(i=>setTimeout(i,1e3))}}}readSamples(e){return new Promise((t,i)=>{this.waiters.push({bytes:e*2,resolve:t,reject:i}),this.serve()})}async close(){this.closing=!0,this.ws?.close(1e3),this.ws=null,this.fail(new $("The radio was stopped.",v.UsbTransferError))}open(){if(this.opening)return this.opening;this.closing=!1;let e=new URLSearchParams({freq_hz:String(this.freq),rate:String(this.rate),ppm:String(this.ppm)});this.gain!==null&&e.set("gain",String(Math.round(this.gain*10)));let t=`${location.protocol==="https:"?"wss":"ws"}://${location.host}/sdr/iq?${e}`;return this.opening=new Promise((i,s)=>{let n=new WebSocket(t);n.binaryType="arraybuffer";let o=!1;n.onmessage=a=>{if(typeof a.data=="string"){let h=a.data;try{h=JSON.parse(a.data).error??h}catch{}let c=new $(String(h),v.UsbTransferError);o||s(c),this.fail(c);return}o||(o=!0,this.reconnects=0,i()),this.take(new Uint8Array(a.data))},n.onclose=()=>{if(this.ws===n&&(this.ws=null),this.opening=null,!o){s(new $("Could not reach the hermes-1 radio.",v.UsbTransferError));return}!this.closing&&this.reconnects<3?(this.reconnects+=1,this.headerLeft=fs,setTimeout(()=>this.open().catch(a=>this.fail(a)),500*this.reconnects)):this.closing||this.fail(new $("The radio stream ended.",v.UsbTransferError))},this.ws=n,this.headerLeft=fs}),this.opening}send(e){this.ws&&this.ws.readyState===WebSocket.OPEN&&this.ws.send(e)}take(e){if(this.headerLeft>0){let t=Math.min(this.headerLeft,e.length);if(this.headerLeft-=t,e=e.subarray(t),e.length===0)return}for(this.chunks.push(e),this.queued+=e.length;this.queued>uo&&this.chunks.length>1;)this.queued-=this.chunks.shift().length;this.serve()}serve(){for(;this.waiters.length&&this.queued>=this.waiters[0].bytes;){let e=this.waiters.shift(),t=new Uint8Array(e.bytes),i=0;for(;i<e.bytes;){let s=this.chunks[0],n=Math.min(s.length,e.bytes-i);t.set(s.subarray(0,n),i),i+=n,n===s.length?this.chunks.shift():this.chunks[0]=s.subarray(n)}this.queued-=e.bytes,e.resolve({frequency:this.freq,data:t.buffer,directSampling:!1})}}drop(){this.chunks=[],this.queued=0}fail(e){let t=this.waiters;this.waiters=[];for(let i of t)i.reject(e)}},wi=class{constructor(){this.device=null}async get(){return this.device=new ms,this.device}};var U=class{constructor(e,t=4){this.handler=e;this.minPixelDelta=t;this.onPointerMove=i=>this.drag(i),this.onPointerUp=i=>this.finish(i),this.onPointerCancel=i=>this.cancel(i)}startDragging(e){e.button==0&&(this.dragData&&(this.handler.cancelDrag(),this.dragData.release()),this.dragData=new gs(e,this.minPixelDelta,this.onPointerMove,this.onPointerUp,this.onPointerCancel),this.dragData.capture(),this.drag(e),e.preventDefault())}drag(e){if(this.dragData===void 0)return;e.preventDefault();let{start:t,moved:i,x:s,y:n}=this.dragData.delta(e);i&&(t&&this.handler.startDrag(),this.handler.drag(s,n))}finish(e){this.dragData!==void 0&&(this.dragData.hasMoved()?(this.handler.finishDrag(),e.preventDefault()):this.handler.onClick(e),this.release())}cancel(e){this.dragData!==void 0&&(this.handler.cancelDrag(),e.preventDefault(),this.release())}release(){this.dragData?.release(),this.dragData=void 0}},gs=class{constructor(e,t,i,s,n){this.minPixelDelta=t;this.move=i;this.up=s;this.cancel=n;this.moved=!1,this.startX=e.clientX,this.startY=e.clientY,this.pointerId=e.pointerId,this.target=e.target}capture(){this.target.addEventListener("pointermove",this.move),this.target.addEventListener("pointerup",this.up),this.target.addEventListener("pointercancel",this.cancel),this.target.setPointerCapture(this.pointerId)}release(){this.target.removeEventListener("pointermove",this.move),this.target.removeEventListener("pointerup",this.up),this.target.removeEventListener("pointercancel",this.cancel),this.target.releasePointerCapture(this.pointerId)}hasMoved(){return this.moved}delta(e){let t=!1;!this.moved&&this.minPixelDelta==0&&(t=!0,this.moved=!0);let i={start:t,moved:this.moved,x:e.clientX-this.startX,y:e.clientY-this.startY};return i.moved||Math.max(Math.abs(i.x),Math.abs(i.y))>=this.minPixelDelta&&(this.moved=!0,i.moved=!0,i.start=!0),i}};function j(r,e){return p`<svg version="1.1" width="16" height="16">
    <title>${r}</title>
    ${e}
  </svg>`}var qr=j("Close",z`<g><path d="M2 4v-2h2l4 4 4 -4h2v2l-4 4 4 4v2h-2l-4 -4 -4 4h-2v-2l4 -4z"></path></g>`),_r=j("Resize",z`<g><path d="M2,2V8L4.25,5.75 10.25,11.75 8,14 14,14 14,8 11.75,10.25 5.75,4.25 8,2Z"></path></g>`),Er=j("Stop playing",z`<g><path d="M3 3v10h10V3z"></path></g>`),Tr=j("Start playing",z`<g><path d="M3 2v12l10 -6z"></path></g>`),Ar=j("Settings",z`<g><path d="M5 1A4 4 0 0 0 3.7 1.2L6.5 4 6 6 4 6.5 1.2 3.7A4 4 0 0 0 1 5 4 4 0 0 0 5 9 4 4 0 0 0 6.6 8.6L12.5 14.5A1.4 1.4 0 0 0 13.6 15 1.4 1.4 0 0 0 15 13.6 1.4 1.4 0 0 0 14.5 12.5L8.6 6.6A4 4 0 0 0 9 5 4 4 0 0 0 5 1z"></path></g>`),kr=j("Help",z`<g>
    <path
      d="M8 1A5 4.5 0 0 0 3 5.5L3 6L5 6L5 5.5A3 2.5 0 0 1 8 3A3 2.5 0 0 1 11 5.5A3 2.5 0 0 1 8 8L7 8L7 9L7 10L7 12L9 12L9 10A5 4.5 0 0 0 13 5.5A5 4.5 0 0 0 8 1z"
    ></path>
    <circle cy="14" cx="8" r="1"></circle>
  </g>`),Br=j("Scroll left",z`<g><path d="m11 2v2l-4 4 4 4v2H9L3 8 9 2Z"></path></g>`),zr=j("Scroll right",z`<g><path d="m5 2v2l4 4 -4 4v2h2L13 8 7 2Z"></path></g>`);function Ir(r,e){return j(r,z`<g>
        <path
          d="M7 1A6 6 0 0 0 1 7A6 6 0 0 0 7 13A6 6 0 0 0 13 7A6 6 0 0 0 7 1zM7 3A4 4 0 0 1 11 7A4 4 0 0 1 7 11A4 4 0 0 1 3 7A4 4 0 0 1 7 3z"
        ></path>
        <path d="M14.5 13l-1.5 1.5 -4 -4 1.5 -1.5z"></path>
        ${e}
      </g>`)}var Lr=Ir("Zoom in",z`<path d="M4 6v2h2v2h2v-2h2v-2h-2v-2h-2v2Z"></path>`),Or=Ir("Zoom out",z`<path d="M4 6v2h6v-2Z"></path>`),Nr=j("Stereo",z`<g><path d="M6 3A5 5 0 0 0 1 8A5 5 0 0 0 6 13A5 5 0 0 0 8 13A5 5 0 0 0 10 13A5 5 0 0 0 15 8A5 5 0 0 0 10 3A5 5 0 0 0 8 3A5 5 0 0 0 6 3zM6 5A3 3 0 0 1 9 8A3 3 0 0 1 6 11A3 3 0 0 1 3 8A3 3 0 0 1 6 5zM10 5A3 3 0 0 1 13 8A3 3 0 0 1 10 11A3 3 0 0 1 10 11A5 5 0 0 0 11 8A5 5 0 0 0 10 5z"></g>`),Ur=j("Reload",z`<g>
    <path d="M8 1A7 7 0 0 0 1 8A7 7 0 0 0 15 8h-2A5 5 0 0 1 3 8A5 5 0 0 1 12 5h-3v2h6v-6h-2v2A7 7 0 0 0 8 1z"></path>
  </g>`),bs=j("Add",z`<g><path d="M2,7h5v-5h2v5h5v2h-5v5h-2v-5h-5z"></path></g>`),Wr=j("Edit",z`<g><path d="M1.9,15.37A1,1 0 0 1 0.63,14.1L2,10 12,0 16,4 6,14ZM2,14 5,13 3,11ZM6,12 14,4 12,2 4,10Z"></path></g>`),Hr=j("Delete",z`<g><path d="M2 2h1l5 5 5 -5h1v1l-5 5 5 5v1h-1l-5 -5 -5 5h-1v-1l5 -5l-5 -5z"></path></g>`),Il=j("Update",z`<g><path d="M1 1L3 3A7 7 0 0 0 1 8A7 7 0 0 0 8 15v-2A5 5 0 0 1 3 8A5 5 0 0 1 4.5 4.5L7 7v-6h-6zM8 1v2A5 5 0 0 1 13 8A5 5 0 0 1 11.5 11.5L9 9v6h6L13 13A7 7 0 0 0 15 8A7 7 0 0 0 8 1z"></path></g>`),jr=j("Presets",z`<g><path d="M1,1h6v6h-6zM3,3v2h2v-2zM9,1h6v6h-6zM11,3v2h2v-2zM1,9h6v6h-6zM3,11v2h2v-2zM9,9h6v6h-6zM11,11v2h2v-2z"></path></g>`),Vr=p`<svg version="1.1" width="10" height="9">
  <g><path d="M1,8h8l-4,-6z"></path></g>
</svg>`,Zr=p`<svg version="1.1" width="10" height="9">
  <g><path d="M1,1h8l-4,6z"></path></g>
</svg>`;var Y=x`
  :host {
    font-family: Arial, Helvetica, sans-serif;
  }

  @media (prefers-color-scheme: dark) {
    input,
    select {
      background: #222;
      color: #ddd;
    }
  }

  rr-window {
    bottom: calc(1em + 24px);
    right: 1em;
  }

  @media (max-width: 778px) {
    rr-window {
      bottom: calc(1em + 48px);
    }
  }

  button:has(svg[width="16"][height="16"]) {
    padding-inline: 0;
    width: 24px;
    height: 24px;
  }

  button > svg[width="16"][height="16"] {
    display: block;
    width: 16px;
    height: 16px;
    margin: auto;
  }
`;var K=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},W=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},Qr,T=class extends b{constructor(){super(...arguments),this.label="",this.resizeable=!1,this.closeable=!1,this.fixed=!1,this.closed=!1,this.modal=!1,this.moving=!1}set position(e){this.pendingPosition=e}get position(){return this.pendingPosition||this.getPosition()}set size(e){this.pendingSize=e}get size(){return this.pendingSize||this.getSize()}static get styles(){return[Y,x`
        :host {
          position: absolute;
          width: auto;
          height: auto;
          display: flex;
          flex-direction: column;
          box-sizing: border-box;
        }

        :host(.inline) {
          position: initial;
          display: inline-block;
        }

        .label {
          display: flex;
          flex-direction: row;
          align-items: center;
          border: 2px solid var(--ips-border-color);
          border-bottom: none;
          border-radius: 10px 10px 0 0;
          padding: 3px 8px;
          background: var(--ips-label-bg-active);
          color: var(--ips-label-color);
          cursor: grab;
        }

        .label.modal {
          cursor: default;
        }

        :host(.inactive) .label {
          background: var(--ips-label-bg-idle);
        }

        .label.moving {
          cursor: grabbing;
        }

        .label-left,
        .label-middle,
        .label-right {
          display: inline-block;
        }

        .label-middle {
          flex: 1;
        }

        .label-left {
          margin-right: 8px;
        }

        .label-right {
          margin-left: 8px;
        }

        .content {
          position: relative;
          box-sizing: border-box;
          border: 2px solid var(--ips-border-color);
          border-radius: 0 0 10px 10px;
          padding: 1ex;
          background: var(--ips-background);
          color: var(--ips-color);
        }

        .contentView {
          width: 100%;
          height: 100%;
        }

        .content.resizeable {
          padding: 1ex max(1ex + 6px, 16px) max(1ex + 6px, 16px) 1ex;
          border-bottom-right-radius: 0;
        }

        .content.resizeable .contentView {
          overflow: auto;
        }

        .right-resizer {
          position: absolute;
          top: 0;
          right: 0;
          bottom: 16px;
          width: 2px;
          border: solid var(--ips-background);
          border-width: 8px 4px 0 11px;
          background: var(--ips-border-color);
          cursor: ew-resize;
        }

        .bottom-resizer {
          position: absolute;
          left: 0;
          bottom: 0;
          right: 16px;
          height: 2px;
          border: solid var(--ips-background);
          border-width: 11px 0 4px 8px;
          border-bottom-left-radius: 10px;
          background: var(--ips-border-color);
          cursor: ns-resize;
        }

        .corner-resizer {
          position: absolute;
          bottom: 0;
          right: 0;
          width: 16px;
          height: 16px;
          fill: var(--ips-border-color);
          cursor: nwse-resize;
        }

        .modalbg {
          position: fixed;
          top: 0;
          left: 0;
          bottom: 0;
          right: 0;
          background: rgba(255, 255, 255, 0.5);
          z-index: -1;
        }

        :host {
          --ips-border-color: var(--rr-window-border-color, black);
          --ips-background: var(--rr-window-background, white);
          --ips-color: var(--rr-window-color, black);
          --ips-label-bg-idle: var(--rr-label-bg-idle, #53577f);
          --ips-label-bg-active: var(--rr-label-bg-active, #4f5fff);
          --ips-label-color: var(--rr-label-color, white);
        }

        @media (prefers-color-scheme: dark) {
          :host {
            --ips-border-color: var(--rr-window-border-color, #ddd);
            --ips-background: var(--rr-window-background, black);
            --ips-color: var(--rr-window-color, #ddd);
            --ips-label-bg-idle: var(--rr-label-bg-idle, #53577f);
            --ips-label-bg-active: var(--rr-label-bg-active, #1f2f7f);
            --ips-label-color: var(--rr-label-color, white);
          }
        }

        @media (max-width: 450px) {
          :host {
            position: initial;
            max-height: 40vh;
          }

          :host(.inactive) .content {
            display: none;
          }

          :host:has(.modalbg) {
            position: absolute;
            .content {
              display: block;
            }
          }

          .label {
            border: 1px solid var(--ips-border-color);
            border-bottom: none;
            border-radius: 0;
          }

          .content {
            border: 1px solid var(--ips-border-color);
            border-radius: 0;
            overflow: scroll;
          }

          .content.resizeable {
            padding: 1ex;
            width: 100% !important;
            height: 100% !important;
          }

          .right-resizer,
          .bottom-resizer,
          .corner-resizer {
            display: none;
          }
        }
      `]}render(){return this.closed?m:p`${this.modal?p`<div class="modalbg"></div>`:m}
      <div
        class="label${this.moving?" moving":""}${this.modal?" modal":""}"
        @pointerdown=${this.onLabelPointerDown}
      >
        <div class="label-left" @pointerdown=${this.noPointerDown}>
          <slot name="label-left"></slot>
        </div>
        <div class="label-middle"><slot name="label">${this.label}</slot></div>
        <div class="label-right" @pointerdown=${this.noPointerDown}>
          <slot name="label-right"></slot>${this.closeable?p`<button id="close" @click=${this.onClosePressed}>
                ${qr}
              </button>`:m}
        </div>
      </div>
      <div class="content${this.resizeable?" resizeable":""}">
        <div class="contentView"><slot></slot></div>
        ${this.resizeable?p`<div
                class="right-resizer"
                @pointerdown=${this.onRightResizerPointerDown}
              ></div>
              <div
                class="bottom-resizer"
                @pointerdown=${this.onBottomResizerPointerDown}
              ></div>
              <div
                class="corner-resizer"
                @pointerdown=${this.onCornerResizerPointerDown}
              >
                ${_r}
              </div>`:m}
      </div>`}connectedCallback(){super.connectedCallback(),this.addEventListener("click",e=>this.onSelect(e)),Ve?.register(this)}disconnectedCallback(){super.disconnectedCallback(),Ve?.unregister(this)}firstUpdated(e){super.firstUpdated(e),this.doUpdates(e)}updated(e){super.updated(e),this.doUpdates(e)}doUpdates(e){e.has("closed")&&(Ve?.show(!this.closed,this),this.closed||(this.modal||(this.moveController=new U(new ws(this),0)),this.rightResizeController=new U(new qt(this,this.content,!0,!1),0),this.bottomResizeController=new U(new qt(this,this.content,!1,!0),0),this.cornerResizeController=new U(new qt(this,this.content,!0,!0),0),this.dispatchEvent(new Ss))),this.closed||(this.modal&&(this.pendingSize=void 0,this.pendingPosition=void 0,this.setCenterPosition(),setTimeout(()=>Ve?.select(this),0)),this.pendingSize&&(this.setSize(this.pendingSize),this.pendingSize=void 0),this.pendingPosition&&(this.setPosition(this.pendingPosition),this.pendingPosition=void 0))}getPosition(){if(!(this.closed||this.offsetWidth==0&&this.offsetHeight==0)&&getComputedStyle(this).position=="absolute")return{top:this.offsetTop,left:this.offsetLeft,bottom:visualViewport.height-this.offsetTop-this.offsetHeight,right:visualViewport.width-this.offsetLeft-this.offsetWidth}}getSize(){if(!(!this.resizeable||!this.content||this.closed||this.offsetWidth==0&&this.offsetWidth==0)&&getComputedStyle(this).position=="absolute")return{width:this.offsetWidth,height:this.content.offsetHeight}}setCenterPosition(){let e=this.offsetWidth,t=this.offsetHeight;this.style.left=`calc(50vw - ${e/2}px)`,this.style.top=`calc(50vh - ${t/2}px)`,this.style.right="auto",this.style.bottom="auto"}setPosition(e){let t=visualViewport.width,i=visualViewport.height,s=e.left+this.offsetWidth<=t,n=e.right+this.offsetWidth<=t,o=e.top+this.offsetHeight<=i,a=e.bottom+this.offsetHeight<=i,h=e.left<=e.right,c=e.top<=e.bottom;h&&s?(this.style.left=`${e.left}px`,this.style.right="auto"):!h&&n?(this.style.right=`${e.right}px`,this.style.left="auto"):(this.style.left=`${Math.max(0,Math.floor((t-this.offsetWidth)/2))}px`,this.style.right="auto"),c&&o?(this.style.top=`${e.top}px`,this.style.bottom="auto"):!c&&a?(this.style.bottom=`${e.bottom}px`,this.style.top="auto"):(this.style.top=`${Math.max(0,Math.floor((i-this.offsetHeight)/2))}px`,this.style.bottom="auto")}setSize(e){if(this.content===void 0)return;let t=visualViewport.width,i=visualViewport.height,s=this.offsetTop+this.content.offsetTop,n=this.offsetLeft+this.content.offsetLeft;e.width>=t&&(e.width=Math.floor(t)),e.height+this.content.offsetTop>=i&&(e.height=Math.floor(i-this.content.offsetTop));let o=n+this.content.offsetWidth<=t,a=s+this.content.offsetHeight<=i;if(!o){let h=Math.floor(t-e.width-this.content.offsetLeft);this.style.left=`${h}px`,this.style.right="auto"}if(!a){let h=Math.floor(i-e.height-this.content.offsetTop);this.style.top=`${h}px`,this.style.bottom="auto"}Ms(this,this.content,e.width,e.height)}onClosePressed(){this.closed=!0,this.dispatchEvent(new xs)}onSelect(e){Ve?.select(this)&&e.stopPropagation()}noPointerDown(e){e.stopPropagation()}onLabelPointerDown(e){this.fixed||this.moveController?.startDragging(e)}onRightResizerPointerDown(e){this.fixed||this.rightResizeController?.startDragging(e)}onBottomResizerPointerDown(e){this.fixed||this.bottomResizeController?.startDragging(e)}onCornerResizerPointerDown(e){this.fixed||this.cornerResizeController?.startDragging(e)}};K([l({type:String,reflect:!0}),W("design:type",String)],T.prototype,"label",void 0);K([l({type:Boolean,reflect:!0}),W("design:type",Boolean)],T.prototype,"resizeable",void 0);K([l({type:Boolean,reflect:!0}),W("design:type",Boolean)],T.prototype,"closeable",void 0);K([l({type:Boolean,reflect:!0}),W("design:type",Boolean)],T.prototype,"fixed",void 0);K([l({type:Boolean,reflect:!0}),W("design:type",Boolean)],T.prototype,"closed",void 0);K([l({type:Boolean,reflect:!0}),W("design:type",Boolean)],T.prototype,"modal",void 0);K([l({attribute:!1}),W("design:type",Object),W("design:paramtypes",[Object])],T.prototype,"position",null);K([l({attribute:!1}),W("design:type",Object),W("design:paramtypes",[Object])],T.prototype,"size",null);K([w(),W("design:type",Boolean)],T.prototype,"moving",void 0);K([y(".content"),W("design:type",typeof(Qr=typeof HTMLDivElement<"u"&&HTMLDivElement)=="function"?Qr:Object)],T.prototype,"content",void 0);T=K([S("rr-window")],T);function ot(r){class e extends r{set closed(i){this.pendingClosed=i}get closed(){return this.pendingClosed!==void 0?this.pendingClosed:this.window?.closed||!1}set position(i){this.pendingPosition=i}get position(){return this.pendingPosition||this.window?.position}set size(i){this.pendingSize=i}get size(){return this.pendingSize||this.window?.size}firstUpdated(i){super.firstUpdated(i),this.doUpdate()}updated(i){super.updated(i),this.doUpdate()}doUpdate(){this.pendingClosed!==void 0&&this.window&&(this.window.closed=this.pendingClosed,this.pendingClosed=void 0),this.pendingSize!==void 0&&this.window&&(this.window.size=this.pendingSize,this.pendingSize=void 0),this.pendingPosition!==void 0&&this.window&&(this.window.position=this.pendingPosition,this.pendingPosition=void 0)}}return K([l({type:Boolean,reflect:!0}),W("design:type",Boolean),W("design:paramtypes",[Boolean])],e.prototype,"closed",null),K([l({attribute:!1}),W("design:type",Object),W("design:paramtypes",[Object])],e.prototype,"position",null),K([l({attribute:!1}),W("design:type",Object),W("design:paramtypes",[Object])],e.prototype,"size",null),e}function Gr(r){let e=r.getBoundingClientRect(),t=e.left+window.scrollX,i=e.top+window.scrollY;r.style.left=`${t}px`,r.style.top=`${i}px`,r.style.right="auto",r.style.bottom="auto"}function po(r,e,t){let i=r.offsetLeft,s=r.offsetTop;e>visualViewport.width-r.offsetWidth&&(e=visualViewport.width-r.offsetWidth),t>visualViewport.height-r.offsetHeight&&(t=visualViewport.height-r.offsetHeight),e<0&&(e=0),t<0&&(t=0),(e!=i||t!=s)&&Xr(r,Math.floor(e),Math.floor(t))}function fo(r,e,t,i){let s=r.offsetLeft,n=r.offsetTop,o=e.offsetTop;s+t>visualViewport.width&&(t=visualViewport.width-s),n+o+i>visualViewport.height&&(i=visualViewport.height-n-o),i<32&&(i=32),(t!=e.offsetWidth||i!=e.offsetHeight)&&Ms(r,e,Math.floor(t),Math.floor(i))}function Xr(r,e,t){r.style.left=e+"px",r.style.top=t+"px"}function Ms(r,e,t,i){e.style.width=t+"px",e.style.height=i+"px",e.offsetWidth<r.offsetWidth&&(e.style.width=r.offsetWidth+"px")}var ws=class{constructor(e){this.window=e,this.elemX=e.offsetLeft,this.elemY=e.offsetTop}startDrag(){Gr(this.window),this.window.moving=!0,this.elemX=this.window.offsetLeft,this.elemY=this.window.offsetTop}drag(e,t){po(this.window,this.elemX+e,this.elemY+t)}finishDrag(){this.window.moving=!1,this.window.dispatchEvent(new yi)}cancelDrag(){this.window.moving=!1,Xr(this.window,this.elemX,this.elemY)}onClick(){}},qt=class{constructor(e,t,i,s){this.window=e,this.content=t,this.right=i,this.bottom=s,this.sizeX=t.offsetWidth,this.sizeY=t.offsetHeight}startDrag(){Gr(this.window),this.sizeX=this.content.offsetWidth,this.sizeY=this.content.offsetHeight}drag(e,t){fo(this.window,this.content,this.right?this.sizeX+e:this.sizeX,this.bottom?this.sizeY+t:this.sizeY)}finishDrag(){this.window.dispatchEvent(new yi),this.window.dispatchEvent(new vs)}cancelDrag(){Ms(this.window,this.content,this.sizeX,this.sizeY)}onClick(){}},ys=class{constructor(){this.windows=[]}register(e){this.windows.unshift(e),this.update()}unregister(e){let t=this.windows.findIndex(i=>i===e);t<0||(this.windows.splice(t,1),this.update())}show(e,t){e||this.hide(t)}select(e){if(this.windows[this.windows.length-1]===e)return!1;let t=this.windows.findIndex(i=>i===e&&!i.closed);return t<0?!1:(this.windows.splice(t,1),this.windows.push(e),this.update(),!0)}hide(e){if(this.windows[0]===e)return;let t=this.windows.findIndex(i=>i===e);t<0||(this.windows.splice(t,1),this.windows.unshift(e),this.update())}update(){if(this.windows.length==0)return;let e=this.windows.length-1;for(let t=0;t<e;++t)this.windows[t].classList.add("inactive"),this.windows[t].style.zIndex=String(t);this.windows[e].classList.remove("inactive"),this.windows[e].style.zIndex=String(e)}},Ve;function Yr(){Ve||(Ve=new ys)}var yi=class extends Event{constructor(){super("rr-window-moved",{bubbles:!0,composed:!0})}},vs=class extends Event{constructor(){super("rr-window-resized",{bubbles:!0,composed:!0})}},xs=class extends Event{constructor(){super("rr-window-closed",{bubbles:!0,composed:!0})}},Ss=class extends Event{constructor(){super("rr-window-open",{bubbles:!0,composed:!0})}};var ht=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},at=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},Ze=class extends b{constructor(){super(...arguments),this.min=0,this.frequency=0,this._scale=1,this.step=1}get scale(){return this._scale}set scale(e){if(e!=1&&e!=1e3&&e!=1e6)return;let t=this._scale;this._scale=e,this.requestUpdate("scale",t)}static get styles(){return[x`
        input {
          width: 13ex;
        }

        @media (prefers-color-scheme: dark) {
          input,
          select {
            background: #222;
            color: #ddd;
          }
        }
      `]}render(){return p`<input
        type="number"
        id="frequency"
        .step=${String(this.step/this.scale)}
        .value=${String(this.frequency/this.scale)}
        @change=${this.onFrequencyChange}
      /><select id="scale" @change=${this.onScaleChange}>
        <option value="1" .selected=${this.scale==1}>Hz</option>
        <option value="1000" .selected=${this.scale==1e3}>kHz</option>
        <option value="1000000" .selected=${this.scale==1e6}>MHz</option>
      </select>`}onFrequencyChange(e){let t=e.target,i=Number(t.value);if(!isNaN(i)){let s=i*this.scale;if(s>=this.min&&(this.max===void 0||s<=this.max)){this.frequency=i*this.scale,this.dispatchEvent(new Event("change"));return}}t.value=String(this.frequency/this.scale)}onScaleChange(e){let t=e.target,i=Number(t.selectedOptions[0].value);this.scale=i,this.dispatchEvent(new Event("scale-change"))}};ht([l({type:Number,reflect:!0}),at("design:type",Number)],Ze.prototype,"min",void 0);ht([l({type:Number,reflect:!0}),at("design:type",Number)],Ze.prototype,"max",void 0);ht([l({type:Number,reflect:!0}),at("design:type",Number)],Ze.prototype,"frequency",void 0);ht([l({type:Number,reflect:!0}),at("design:type",Number),at("design:paramtypes",[Number])],Ze.prototype,"scale",null);ht([l({type:Number,reflect:!0}),at("design:type",Number)],Ze.prototype,"step",void 0);Ze=ht([S("rr-frequency-input")],Ze);var E=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},A=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},Kr,Jr,D=class extends ot(b){constructor(){super(...arguments),this.inline=!1,this.hidden=!1,this.tunedFrequency=885e5,this.scale=1e3,this.tuningStep=1e3,this.scheme="WBFM",this.bandwidth=15e4,this.stereo=!0,this.squelch=0,this.gain=null,this.sortColumn="frequency",this.presets=[],this.sortedIndices=[],this.editorOpen=!1,this.editorContent={name:"",tunedFrequency:this.tunedFrequency,scale:this.scale,tuningStep:this.tuningStep,scheme:this.scheme,bandwidth:this.bandwidth,stereo:this.stereo,squelch:this.squelch,gain:this.gain}}static get styles(){return[Y,x`
        table {
          border-collapse: collapse;
          width: 100%;
          cursor: default;
        }

        tr.active {
          background: #7bd;
        }

        tr:nth-child(even) {
          background: #eee;
          &.active {
            background: #6bd;
          }
        }

        td:nth-child(n + 2) {
          width: 0;
        }

        th,
        td {
          text-wrap: nowrap;
          padding: 0.4ex 0.8ex;
          cursor: pointer;
        }

        td:first-child {
          max-width: 15ex;
          text-overflow: ellipsis;
          overflow: hidden;
        }

        svg {
          vertical-align: text-top;
        }

        a svg {
          fill: #22e;
        }

        .buttonIllustration {
          position: relative;
          top: 0.5ex;
          margin-top: -2ex;
          z-index: 0;
        }

        #preset-editor {
          bottom: inherit;
          right: inherit;
          margin: auto;

          div:first-child {
            margin-bottom: 1ex;
          }
          div:last-child {
            margin-top: 1ex;
          }
        }

        @media (prefers-color-scheme: dark) {
          tr.active {
            background: #135;
          }

          tr:nth-child(even) {
            background: #333;
            &.active {
              background: #147;
            }
          }

          a svg {
            fill: #55f;
          }
        }
      `]}render(){return p`<rr-window
        label=${this.selectedIndex===void 0?"Presets":`Current preset: ${this.presets[this.selectedIndex].name}`}
        id="presets"
        class=${this.inline?"inline":""}
        closeable
        .closed=${this.closed}
        .position=${this.position}
        .size=${this.size}
        .fixed=${this.inline}
        .resizeable=${!0}
      >
        <button
          slot="label-left"
          .disabled=${this.selectedIndex!==void 0}
          @click=${this.onAddClick}
        >
          ${bs}
        </button>
        <table>
          <tr>
            <th id="name" @click=${this.onHeaderClick}>
              Name${this.getSortArrow("name")}
            </th>
            <th id="frequency" @click=${this.onHeaderClick}>
              Frequency${this.getSortArrow("frequency")}
            </th>
            <th id="mode" @click=${this.onHeaderClick}>
              Mode${this.getSortArrow("mode")}
            </th>
            <th></th>
          </tr>
          ${this.sortedIndices.map(e=>p`<tr
                data-index=${e}
                class=${e==this.selectedIndex?"active":""}
                @click=${this.onRowClick}
              >
                <td>${this.presets[e].name}</td>
                <td>
                  ${vi(this.presets[e].tunedFrequency,this.presets[e].scale)}
                </td>
                <td>${this.presets[e].scheme}</td>
                <td>
                  <a href="javascript:0" @click=${this.onRowEditClick}
                    >${Wr}</a
                  ><a href="javascript:0" @click=${this.onRowDeleteClick}
                    >${Hr}</a
                  >
                </td>
              </tr>`)}
        </table>
        ${this.presets.length==0?p`<p style="max-width: 50ex">
              You can use Presets to flip quickly to your favorite stations or
              frequencies. Click the
              <button disabled class="buttonIllustration">${bs}</button>
              button on this window's top left corner to add the current
              frequency to the presets.
            </p>`:m}
      </rr-window>

      <rr-window
        id="preset-editor"
        .label=${this.editorTitle||""}
        closeable
        modal
        .closed=${!this.editorOpen}
        @rr-window-open=${this.onEditorOpen}
        @rr-window-closed=${this.onEditorClosed}
      >
        <div>
          <label for="presetName">Name: </label
          ><input
            id="presetName"
            type="text"
            .value=${this.editorContent.name}
            @keydown=${this.onEditorNameKeydown}
            @input=${this.onEditorNameChange}
          />
        </div>
        <div>
          Frequency:
          <b
            >${vi(this.editorContent.tunedFrequency,this.editorContent.scale)}</b
          >, Tuning step:
          <b>${vi(this.editorContent.tuningStep,1)}</b>
        </div>
        <div>
          Modulation:
          <b
            >${this.editorContent.scheme}${q(this.editorContent.scheme).hasStereo()?this.editorContent.stereo?" Stereo":" Mono":m}</b
          >${q(this.editorContent.scheme).hasBandwidth()?p`, Bandwidth:
                <b>${vi(this.editorContent.bandwidth,1)}</b>`:m}
        </div>
        <div>
          Gain:
          <b
            >${this.editorContent.gain===null?"Auto":this.editorContent.gain}</b
          >${q(this.editorContent.scheme).hasSquelch()?p`, Squelch: <b>${this.editorContent.squelch}</b>`:m}
        </div>
        ${this.editorIndex!==void 0?p`<div>
              <button @click=${this.onEditorReplaceClick}>
                Replace with current settings
              </button>
            </div>`:m}
        <div>
          <button
            .disabled=${this.editorValidationError!==void 0}
            @click=${this.onEditorSaveClick}
          >
            Save</button
          >${this.editorValidationError!==void 0?p` <i>${this.editorValidationError}</i>`:m}
        </div>
      </rr-window>`}willUpdate(e){super.willUpdate(e),(e.has("presets")||e.has("sortColumn"))&&this.updatePresetLists(),this.findSelectedIndex()}updatePresetLists(){let e=[...this.presets.keys()];e.sort(this.getSortFormula()),this.sortedIndices=e}onAddClick(e){this.editorTitle="New Preset",this.editorIndex=void 0,this.editorContent={name:"",tunedFrequency:this.tunedFrequency,scale:this.scale,tuningStep:this.tuningStep,scheme:this.scheme,bandwidth:this.bandwidth,stereo:this.stereo,squelch:this.squelch,gain:this.gain},this.checkValidEditor(),this.editorOpen=!0}onEditorNameKeydown(e){e.key=="Enter"?(e.preventDefault(),this.onEditorSaveClick()):e.key=="Escape"&&(e.preventDefault(),this.onEditorClosed())}onEditorNameChange(e){let i=e.target.value;this.editorContent.name=i,this.checkValidEditor()}onEditorReplaceClick(){this.editorContent={name:this.editorContent.name,tunedFrequency:this.tunedFrequency,scale:this.scale,tuningStep:this.tuningStep,scheme:this.scheme,bandwidth:this.bandwidth,stereo:this.stereo,squelch:this.squelch,gain:this.gain},this.checkValidEditor()}checkValidEditor(){if(this.editorContent.name==""){this.editorValidationError="Preset name is empty";return}let e=this.presets.findIndex(t=>t.name==this.editorContent.name);if(e>=0&&e!=this.editorIndex){this.editorValidationError="There is another preset with that name";return}if(e=this.presets.findIndex(t=>en(t,this.editorContent)),e>=0&&e!=this.editorIndex){this.editorValidationError=`There is an identical preset: ${this.presets[e].name}`;return}this.editorValidationError=void 0}onEditorSaveClick(){let e=[...this.presets];this.editorIndex===void 0||this.editorIndex>=e.length?e.push({...this.editorContent}):e[this.editorIndex]={...this.editorContent},this.editorOpen=!1,this.presets=e,this.dispatchEvent(new xi)}onEditorOpen(){this.presetName&&this.presetName.focus()}onEditorClosed(){this.editorOpen=!1}onRowClick(e){let t=this.getIndex(e);t!==void 0&&(this.selectedIndex=t,this.dispatchEvent(new $s))}onRowEditClick(e){e.stopPropagation();let t=this.getIndex(e);if(t===void 0)return;let i={...this.presets[t]};this.editorTitle=`Editing Preset "${i.name}"`,this.editorIndex=t,this.editorContent=i,this.checkValidEditor(),this.editorOpen=!0}onRowDeleteClick(e){e.stopPropagation();let t=this.getIndex(e);if(t===void 0)return;let i=[...this.presets];i.splice(t,1),this.selectedIndex=void 0,this.presets=i,this.dispatchEvent(new xi)}getIndex(e){let t=e.target;for(;t!=null&&t.tagName!="TR";)t=t.parentElement;if(t==null)return;let i=Number(t.dataset.index);if(!isNaN(i))return i}onHeaderClick(e){let t=e.currentTarget.id,i=`-${t}`;this.sortColumn===t?this.sortColumn=i:this.sortColumn=t,this.dispatchEvent(new Rs)}getSortArrow(e){return this.sortColumn===e?Zr:this.sortColumn===`-${e}`?Vr:m}getSortFormula(){let e=this.sortColumn||"frequency",t=e[0]=="-";t&&(e=e.substring(1));let i;switch(e){case"name":i=(s,n)=>this.presets[s].name.localeCompare(this.presets[n].name);break;case"mode":i=(s,n)=>this.presets[s].scheme.localeCompare(this.presets[n].scheme);break;default:i=(s,n)=>this.presets[s].tunedFrequency-this.presets[n].tunedFrequency;break}return t?(s,n)=>i(n,s):i}findSelectedIndex(){let e=this.presets.findIndex(t=>en(t,this));e<0?this.selectedIndex=void 0:this.selectedIndex=e}};E([l({attribute:!1}),A("design:type",Boolean)],D.prototype,"inline",void 0);E([l({attribute:!1}),A("design:type",Boolean)],D.prototype,"hidden",void 0);E([l({attribute:!1}),A("design:type",Number)],D.prototype,"tunedFrequency",void 0);E([l({attribute:!1}),A("design:type",Number)],D.prototype,"scale",void 0);E([l({attribute:!1}),A("design:type",Number)],D.prototype,"tuningStep",void 0);E([l({attribute:!1}),A("design:type",String)],D.prototype,"scheme",void 0);E([l({attribute:!1}),A("design:type",Number)],D.prototype,"bandwidth",void 0);E([l({attribute:!1}),A("design:type",Boolean)],D.prototype,"stereo",void 0);E([l({attribute:!1}),A("design:type",Number)],D.prototype,"squelch",void 0);E([l({attribute:!1}),A("design:type",Object)],D.prototype,"gain",void 0);E([l({attribute:!1}),A("design:type",Number)],D.prototype,"selectedIndex",void 0);E([l({attribute:!1}),A("design:type",String)],D.prototype,"sortColumn",void 0);E([l({attribute:!1}),A("design:type",Array)],D.prototype,"presets",void 0);E([w(),A("design:type",Array)],D.prototype,"sortedIndices",void 0);E([w(),A("design:type",String)],D.prototype,"editorTitle",void 0);E([w(),A("design:type",Boolean)],D.prototype,"editorOpen",void 0);E([w(),A("design:type",Number)],D.prototype,"editorIndex",void 0);E([w(),A("design:type",String)],D.prototype,"editorValidationError",void 0);E([w(),A("design:type",Object)],D.prototype,"editorContent",void 0);E([y("#presets"),A("design:type",typeof(Kr=typeof T<"u"&&T)=="function"?Kr:Object)],D.prototype,"window",void 0);E([y("#presetName"),A("design:type",typeof(Jr=typeof HTMLInputElement<"u"&&HTMLInputElement)=="function"?Jr:Object)],D.prototype,"presetName",void 0);D=E([S("rr-presets")],D);var $s=class extends Event{constructor(){super("rr-preset-selected",{bubbles:!0,composed:!0})}},xi=class extends Event{constructor(){super("rr-presets-changed",{bubbles:!0,composed:!0})}},Rs=class extends Event{constructor(){super("rr-presets-sorted",{bubbles:!0,composed:!0})}};function en(r,e){return r.tunedFrequency===e.tunedFrequency&&r.scale===e.scale&&r.tuningStep===e.tuningStep&&r.bandwidth===e.bandwidth&&r.stereo===e.stereo&&r.squelch===e.squelch&&r.gain===e.gain}function vi(r,e){switch(e){case 1e3:return`${String(r/1e3)} kHz`;case 1e6:return`${String(r/1e6)} MHz`;default:return`${String(r)} Hz`}}var B=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},I=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},tn,_=class extends ot(b){constructor(){super(...arguments),this.inline=!1,this.showSettings=!0,this.showHelp=!0,this.needsReload=!1,this.playing=!1,this.scale=1e3,this.centerFrequency=885e5,this.tunedFrequency=885e5,this.tuningStep=1e3,this.availableSchemes=Je(),this.scheme="WBFM",this.bandwidth=15e4,this.stereo=!0,this.squelch=0,this.stereoStatus=!1,this.gain=null,this.gainDisabled=!1,this.savedGain=0}static get styles(){return[Y,x`
        rr-window {
          right: auto;
          left: 1em;
        }

        .cfgBlock {
          display: inline-flex;
          flex-direction: column;
        }

        #bandwidth {
          width: 9ex;
        }

        #stereoIcon {
          vertical-align: bottom;
          fill: #bbb;
        }

        #stereoIcon.stereo {
          fill: #060;
        }

        #squelch {
          width: 12ex;
        }

        @media (prefers-color-scheme: dark) {
          #stereoIcon {
            fill: #666;
          }

          #stereoIcon.stereo {
            fill: #0b0;
          }
        }

        label[for="centerFrequency"],
        label[for="tunedFrequency"],
        label[for="tuningStep"] {
          width: 16ex;
          display: inline-block;
          text-align: right;
          padding-right: 0.5ex;
        }
      `]}render(){return p`<rr-window
      label="Controls"
      id="controls"
      class=${this.inline?"inline":""}
      .position=${this.position}
      .fixed=${this.inline}
    >
      ${this.needsReload?p`<button slot="label-left" id="needsReload" @click=${this.onReload}>
            ${Ur}
          </button>`:this.playing?p`<button slot="label-left" id="stop" @click=${this.onStop}>
              ${Er}
            </button>`:p`<button slot="label-left" id="start" @click=${this.onStart}>
              ${Tr}
            </button>`}
      <button slot="label-right" id="presets" @click=${this.onPresets}>
        ${jr}
      </button>
      ${this.showSettings?p`<button
            slot="label-right"
            id="settings"
            @click=${this.onSettings}
          >
            ${Ar}
          </button>`:m}
      ${this.showHelp?p`<a slot="label-right" href="help.html" target="_blank"
            ><button id="help">${kr}</button></a
          >`:m}
      <div>
        <label for="centerFrequency">Center frequency: </label
        ><rr-frequency-input
          id="centerFrequency"
          .min=${0}
          .max=${18e8}
          .frequency=${this.centerFrequency}
          .scale=${this.scale}
          .step=${this.tuningStep}
          @change=${this.onCenterFrequencyChange}
          @scale-change=${this.onScaleChange}
        ></rr-frequency-input>
      </div>
      <div>
        <label for="tunedFrequency">Tuned frequency: </label
        ><rr-frequency-input
          id="tunedFrequency"
          min=${0}
          max=${18e8}
          .frequency=${this.tunedFrequency}
          .scale=${this.scale}
          .step=${this.tuningStep}
          @change=${this.onTunedFrequencyChange}
          @scale-change=${this.onScaleChange}
        ></rr-frequency-input>
      </div>
      <div>
        <label for="tuningStep">Tuning step: </label
        ><input
          id="tuningStep"
          type="number"
          min="1"
          max="500000"
          .value=${String(this.tuningStep)}
          @change=${this.onTuningStepChange}
        />
        Hz
      </div>
      <div>
        <label for="scheme">Modulation: </label>
        <select id="scheme" @change=${this.onModeChange}>
          ${this.availableSchemes.map(e=>p`<option value="${e}" .selected=${this.scheme==e}>
                ${e}
              </option>`)}
        </select>
        <div class="cfgBlock">
          <span .hidden=${!q(this.scheme).hasBandwidth()}
            ><label for="bandwidth">Bandwidth: </label
            ><input
              type="number"
              id="bandwidth"
              min="0"
              max="20000"
              step="1"
              .value=${String(this.bandwidth)}
              @change=${this.onBandwidthChange} /></span
          ><span .hidden=${!q(this.scheme).hasStereo()}>
            <label for="stereo">Stereo: </label
            ><input
              type="checkbox"
              id="stereo"
              .checked=${this.stereo}
              @change=${this.onStereoChange}
            />
            <span
              id="stereoIcon"
              class=${this.stereoStatus?"stereo":"mono"}
              .hidden=${!q(this.scheme).hasStereo()||!this.stereo}
              >${Nr}</span
            ></span
          ><span .hidden=${!q(this.scheme).hasSquelch()}>
            <label for="squelch">Squelch: </label
            ><input
              type="range"
              id="squelch"
              min="0"
              max="6"
              step="0.1"
              .value=${String(this.squelch)}
              @input=${this.onSquelchChange}
            />
          </span>
        </div>
      </div>
      <div>
        <label for="gain">Gain: </label
        ><input
          type="range"
          id="gain"
          min="0"
          max="50"
          .value=${this.gain===null?String(this.savedGain):String(this.gain)}
          .disabled=${this.gain===null||this.gainDisabled}
          @input=${this.onGainInput}
        />
        <input
          type="checkbox"
          id="gainAuto"
          .checked=${this.gain===null||this.gainDisabled}
          .disabled=${this.gainDisabled}
          @change=${this.onGainAutoChange}
        />
        <label for="gainAuto">Auto gain</label>
      </div>
    </rr-window>`}onStart(){this.dispatchEvent(new Cs)}onStop(){this.dispatchEvent(new Fs)}onReload(){location.reload()}onPresets(){this.dispatchEvent(new Ds)}onSettings(){this.dispatchEvent(new Ps)}onScaleChange(e){let t=e.target;this.scale=t.scale,this.dispatchEvent(new qs)}onCenterFrequencyChange(e){let t=e.target;this.centerFrequency=t.frequency,this.dispatchEvent(new _s)}onTunedFrequencyChange(e){let t=e.target;this.tunedFrequency=t.frequency,this.dispatchEvent(new Es)}onTuningStepChange(e){let t=e.target,i=Number(t.value);if(isNaN(i)){t.value=String(this.tuningStep);return}this.tuningStep=i,this.dispatchEvent(new Ts)}onModeChange(e){this.scheme=e.target.selectedOptions[0].value,this.dispatchEvent(new As)}onBandwidthChange(e){let t=e.target,i=Number(t.value);if(isNaN(i)){t.value=String(this.bandwidth);return}this.bandwidth=i,this.dispatchEvent(new ks)}onStereoChange(e){let t=e.target;this.stereo=t.checked,this.dispatchEvent(new Bs)}onSquelchChange(e){let t=e.target,i=Number(t.value);(isNaN(i)||i<0)&&(i=0,t.value=String(i)),i>6&&(i=6,t.value=String(i)),this.squelch=i,this.dispatchEvent(new zs)}onGainInput(e){let t=e.target,i=Number(t.value);if(isNaN(i)){t.value=this.gain==null?"":String(this.gain);return}this.gain=i,this.dispatchEvent(new Si)}onGainAutoChange(e){e.target.checked?(this.gain!=null&&(this.savedGain=this.gain),this.gain=null):this.gain=this.savedGain,this.dispatchEvent(new Si)}};B([l({attribute:!1}),I("design:type",Boolean)],_.prototype,"inline",void 0);B([l({attribute:!1}),I("design:type",Boolean)],_.prototype,"showSettings",void 0);B([l({attribute:!1}),I("design:type",Boolean)],_.prototype,"showHelp",void 0);B([l({attribute:!1}),I("design:type",Boolean)],_.prototype,"needsReload",void 0);B([l({attribute:!1}),I("design:type",Boolean)],_.prototype,"playing",void 0);B([l({attribute:!1}),I("design:type",Number)],_.prototype,"scale",void 0);B([l({attribute:!1}),I("design:type",Number)],_.prototype,"centerFrequency",void 0);B([l({attribute:!1}),I("design:type",Number)],_.prototype,"tunedFrequency",void 0);B([l({attribute:!1}),I("design:type",Number)],_.prototype,"tuningStep",void 0);B([l({attribute:!1}),I("design:type",Array)],_.prototype,"availableSchemes",void 0);B([l({attribute:!1}),I("design:type",String)],_.prototype,"scheme",void 0);B([l({attribute:!1}),I("design:type",Number)],_.prototype,"bandwidth",void 0);B([l({attribute:!1}),I("design:type",Boolean)],_.prototype,"stereo",void 0);B([l({attribute:!1}),I("design:type",Number)],_.prototype,"squelch",void 0);B([l({attribute:!1}),I("design:type",Boolean)],_.prototype,"stereoStatus",void 0);B([l({attribute:!1}),I("design:type",Object)],_.prototype,"gain",void 0);B([l({attribute:!1}),I("design:type",Boolean)],_.prototype,"gainDisabled",void 0);B([w(),I("design:type",Number)],_.prototype,"savedGain",void 0);B([y("rr-window"),I("design:type",typeof(tn=typeof T<"u"&&T)=="function"?tn:Object)],_.prototype,"window",void 0);_=B([S("rr-main-controls")],_);var Cs=class extends Event{constructor(){super("rr-start",{bubbles:!0,composed:!0})}},Fs=class extends Event{constructor(){super("rr-stop",{bubbles:!0,composed:!0})}},Ds=class extends Event{constructor(){super("rr-presets",{bubbles:!0,composed:!0})}},Ps=class extends Event{constructor(){super("rr-settings",{bubbles:!0,composed:!0})}},qs=class extends Event{constructor(){super("rr-scale-changed",{bubbles:!0,composed:!0})}},_s=class extends Event{constructor(){super("rr-center-frequency-changed",{bubbles:!0,composed:!0})}},Es=class extends Event{constructor(){super("rr-tuned-frequency-changed",{bubbles:!0,composed:!0})}},Ts=class extends Event{constructor(){super("rr-tuning-step-changed",{bubbles:!0,composed:!0})}},As=class extends Event{constructor(){super("rr-scheme-changed",{bubbles:!0,composed:!0})}},ks=class extends Event{constructor(){super("rr-bandwidth-changed",{bubbles:!0,composed:!0})}},Bs=class extends Event{constructor(){super("rr-stereo-changed",{bubbles:!0,composed:!0})}},zs=class extends Event{constructor(){super("rr-squelch-changed",{bubbles:!0,composed:!0})}},Si=class extends Event{constructor(){super("rr-gain-changed",{bubbles:!0,composed:!0})}};var ae=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},we=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},sn,mo=(()=>{let r=new Set([256e3]);for(let t=1024e3;t<3e6;t+=256e3)r.add(t);for(let t=96e4;t<3e6;t+=192e3)r.add(t);let e=[...r];return e.sort((t,i)=>Number(t)-Number(i)),e})(),go=(()=>{let r=new Array;for(let e=32;e<=32768;e*=2)r.push(e);return r})(),bo=new Map([["default","Default method"],["directSampling","Direct sampling"],["upconverter","External upconverter"]]),wo=new Map([["Q","Q"],["I","I"]]),yo=new Map([[50,"Europe"],[75,"USA"]]),vo=new Map([["cpu","Use more CPU"],["latency","Have more latency"],["quality","Have worse quality"]]),G=class extends ot(b){constructor(){super(...arguments),this.inline=!1,this.playing=!1,this.sampleRate=1024e3,this.ppm=0,this.fftSize=2048,this.fmDeemph=50,this.biasTee=!1,this.lowFrequencyMethod={name:"default",channel:"Q",frequency:1e8,biasTee:!1},this.performanceTradeoff="cpu"}static get styles(){return[Y]}render(){return p`<rr-window
      label="Settings"
      id="settings"
      closeable
      class=${this.inline?"inline":""}
      .position=${this.position}
      .fixed=${this.inline}
    >
      <div>
        <label for="sampleRate">Sample rate: </label
        ><select
          id="sampleRate"
          .disabled=${this.playing}
          @change=${this.onSampleRateChange}
        >
          ${mo.map(e=>p`<option value=${e} .selected=${this.sampleRate==e}>
                ${e}
              </option>`)}
        </select>
      </div>
      <div>
        <label for="ppm">Clock correction: </label
        ><input
          id="ppm"
          type="number"
          min="-500"
          max="500"
          step="1"
          .value=${String(this.ppm)}
          @change=${this.onPpmChange}
        />PPM
      </div>
      <div>
        <label for="fftSize">FFT size: </label
        ><select id="fftSize" @change=${this.onFftSizeChange}>
          ${go.map(e=>p`<option value=${e} .selected=${this.fftSize==e}>
                ${e}
              </option>`)}
        </select>
      </div>
      <div>
        <label for="fmDeemph">WBFM de-emphasis: </label
        ><select
          id="fmDeemph"
          .disabled=${this.playing}
          @change=${this.onFmDeemphChange}
        >
          ${yo.entries().map(e=>p`<option value=${e[0]} .selected=${this.fmDeemph==e[0]}>
                ${e[0]}µs &mdash; ${e[1]}
              </option>`)}
        </select>
      </div>
      <div>
        <label for="biasTee">Bias T: </label
        ><input
          type="checkbox"
          id="biasTee"
          .checked=${this.biasTee}
          @change=${this.onBiasTeeChange}
        />
      </div>
      <div>
        <label for="lowFreqMethod">0-29MHz method: </label
        ><select id="lowFreqMethod" @change=${this.onLowFrequencyMethodChange}>
          ${bo.entries().map(([e,t])=>p`<option
                value=${String(e)}
                .selected=${this.lowFrequencyMethod.name==e}
              >
                ${t}
              </option>`)}
        </select>
      </div>
      <div .hidden=${this.lowFrequencyMethod.name!="directSampling"}>
        <label for="directSamplingChannel">Direct sampling channel: </label
        ><select
          id="directSamplingChannel"
          @change=${this.onDirectSamplingChannelChange}
        >
          ${wo.entries().map(([e,t])=>p`<option
                value=${String(e)}
                .selected=${this.lowFrequencyMethod.channel==e}
              >
                ${t}
              </option>`)}
        </select>
      </div>
      <div .hidden=${this.lowFrequencyMethod.name!="upconverter"}>
        <label for="upconverterFrequency">Upconverter frequency: </label
        ><input
          type="number"
          id="upconverterFrequency"
          min="1"
          max="1800000000"
          step="1"
          .value=${String(this.lowFrequencyMethod.frequency)}
          @change=${this.onUpconverterFrequencyChange}
        />
      </div>
      <div .hidden=${this.lowFrequencyMethod.name!="upconverter"}>
        <label for="upconverterBiasTee">Use bias T for upconverter: </label
        ><input
          type="checkbox"
          id="upconverterBiasTee"
          .checked=${this.lowFrequencyMethod.biasTee}
          @change=${this.onUpconverterBiasTeeChange}
        />
      </div>
      <div>
        <label for="performanceTradeoff">Performance trade-off: </label
        ><select
          id="performanceTradeoff"
          .disabled=${this.playing}
          @change=${this.onPerformanceTradeoffChange}
        >
          ${vo.entries().map(e=>p`<option
                value=${e[0]}
                .selected=${this.performanceTradeoff==e[0]}
              >
                ${e[1]}
              </option>`)}
        </select>
      </div>
    </rr-window>`}onSampleRateChange(e){this.sampleRate=Number(e.target.selectedOptions[0].value),this.dispatchEvent(new Is)}onPpmChange(e){let t=e.target,i=Number(t.value);if(isNaN(i)){t.value=String(this.ppm);return}this.ppm=i,this.dispatchEvent(new Ls)}onFftSizeChange(e){this.fftSize=Number(e.target.selectedOptions[0].value),this.dispatchEvent(new Os)}onFmDeemphChange(e){this.fmDeemph=Number(e.target.selectedOptions[0].value),this.dispatchEvent(new Ns)}onBiasTeeChange(e){this.biasTee=e.target.checked,this.dispatchEvent(new Us)}onLowFrequencyMethodChange(e){let t={...this.lowFrequencyMethod};t.name=e.target.selectedOptions[0].value,this.lowFrequencyMethod=t,this.dispatchEvent(new lt)}onDirectSamplingChannelChange(e){let t={...this.lowFrequencyMethod};t.channel=e.target.selectedOptions[0].value,this.lowFrequencyMethod=t,this.dispatchEvent(new lt)}onUpconverterFrequencyChange(e){let t=e.target,i=Number(t.value);if(isNaN(i)){t.value=String(this.lowFrequencyMethod.frequency);return}let s={...this.lowFrequencyMethod};s.frequency=i,this.lowFrequencyMethod=s,this.dispatchEvent(new lt)}onUpconverterBiasTeeChange(e){let t={...this.lowFrequencyMethod};t.biasTee=e.target.checked,this.lowFrequencyMethod=t,this.dispatchEvent(new lt)}onPerformanceTradeoffChange(e){this.performanceTradeoff=e.target.selectedOptions[0].value,this.dispatchEvent(new Ws)}};ae([l({attribute:!1}),we("design:type",Boolean)],G.prototype,"inline",void 0);ae([l({attribute:!1}),we("design:type",Boolean)],G.prototype,"playing",void 0);ae([l({attribute:!1}),we("design:type",Number)],G.prototype,"sampleRate",void 0);ae([l({attribute:!1}),we("design:type",Number)],G.prototype,"ppm",void 0);ae([l({attribute:!1}),we("design:type",Number)],G.prototype,"fftSize",void 0);ae([l({attribute:!1}),we("design:type",Number)],G.prototype,"fmDeemph",void 0);ae([l({attribute:!1}),we("design:type",Boolean)],G.prototype,"biasTee",void 0);ae([l({attribute:!1}),we("design:type",Object)],G.prototype,"lowFrequencyMethod",void 0);ae([l({attribute:!1}),we("design:type",String)],G.prototype,"performanceTradeoff",void 0);ae([y("rr-window"),we("design:type",typeof(sn=typeof T<"u"&&T)=="function"?sn:Object)],G.prototype,"window",void 0);G=ae([S("rr-settings")],G);var Is=class extends Event{constructor(){super("rr-sample-rate-changed",{bubbles:!0,composed:!0})}},Ls=class extends Event{constructor(){super("rr-ppm-changed",{bubbles:!0,composed:!0})}},Os=class extends Event{constructor(){super("rr-fft-size-changed",{bubbles:!0,composed:!0})}},Ns=class extends Event{constructor(){super("rr-fm-deemph-changed",{bubbles:!0,composed:!0})}},Us=class extends Event{constructor(){super("rr-bias-tee-changed",{bubbles:!0,composed:!0})}},lt=class extends Event{constructor(){super("rr-low-frequency-method-changed",{bubbles:!0,composed:!0})}},Ws=class extends Event{constructor(){super("rr-performance-tradeoff-changed",{bubbles:!0,composed:!0})}};var ct=class extends CustomEvent{constructor(e){super("spectrum-tap",{detail:e,bubbles:!0,composed:!0})}},Qe=class extends CustomEvent{constructor(e){super("spectrum-drag",{detail:e,bubbles:!0,composed:!0})}},Mi=class extends CustomEvent{constructor(e){super("spectrum-highlight-changed",{detail:e,bubbles:!0,composed:!0})}},Ge=class extends CustomEvent{constructor(e){super("spectrum-zoom",{detail:e,bubbles:!0,composed:!0})}},_t=class extends CustomEvent{constructor(e){super("spectrum-decibel-range-changed",{detail:e,bubbles:!0,composed:!0})}};var J=class{constructor(e,t,i,s,n){this.width=t;this.bins=i;this.centerFreq=s;this.bandwidth=n;this.leftBin=Math.floor(e.leftFraction*i),this.visibleBins=Math.floor(e.spanFraction*i),this.leftFrequency=this.binNumberToFrequency(this.leftBin-.5),this.rightFrequency=this.binNumberToFrequency(this.leftBin+this.visibleBins-.5)}zoomed(e){return(e*this.bins-this.leftBin+.5)/this.visibleBins}unzoomed(e){return(this.leftBin+this.visibleBins*e-.5)/this.bins}screenBinToFftBin(e){return(e+this.bins/2)%this.bins}leftCoordToBinNumber(e){return Math.round(this.leftBin+e*this.visibleBins/this.width)}binNumberToCenterCoord(e){return this.width*(e+.5-this.leftBin)/this.visibleBins}binNumberToFrequency(e){return this.centerFreq&&this.bandwidth?this.centerFreq+this.bandwidth*(e/this.bins-.5):this.centerFreq||0}};var rn=1,nn=16,F=class r{constructor(e,t){e===void 0&&(e=1),t===void 0&&(t=.5),e<rn&&(e=rn),e>nn&&(e=nn);let i=1/(2*e);t-i<0&&(t=i),t+i>1&&(t=1-i),this.center=t,this.level=e}zoomed(e){return .5+this.level*(e-this.center)}unzoomed(e){return this.center+(e-.5)/this.level}get leftFraction(){return this.center-1/(2*this.level)}get rightFraction(){return this.center+1/(2*this.level)}get spanFraction(){return 1/this.level}isVisible(e){let t=this.zoomed(e);return 0<=t&&t<1}withCenter(e){return new r(this.level,e)}withMovedCenter(e){return this.withCenter(this.center+e)}withLevel(e){return new r(e,this.center)}withLevelInContext(e,t){let i=this.zoomed(t);if(i<0||i>=1)return this.withLevel(e);let s=t+(.5-i)/e;return new r(e,s)}},H=new F;var dt=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},ut=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},on,an,ye=class extends b{static get styles(){return[x`
        #scope {
          color: var(--rr-scope-color, yellow);
          width: 100%;
          height: 100%;
        }
      `]}render(){return p`<canvas id="scope"></canvas>`}constructor(){super(),this.minDecibels=-100,this.maxDecibels=-30,this.fftSize=2048,this.zoom=H,this.spectrum=new Float32Array(this.fftSize),this.width=this.fftSize,this.addEventListener("click",e=>this.onClick(e))}addFloatSpectrum(e){this.fftSize!=e.length&&(this.fftSize=e.length,this.spectrum=new Float32Array(this.fftSize)),this.spectrum.set(e),this.redraw()}updated(e){super.updated(e),e.has("zoom")&&this.redraw()}redraw(){let e=this.getContext();if(!e)return;let t=e.canvas.offsetWidth,i=e.canvas.offsetHeight;e.canvas.width!=t&&(e.canvas.width=t),e.canvas.height!=i&&(e.canvas.height=i),this.width!=t&&(this.width=t);let s=this.minDecibels,n=this.maxDecibels,o=n-s,a=(1-i)/o;e.clearRect(0,0,e.canvas.width,e.canvas.height),e.strokeStyle=getComputedStyle(this.canvas).getPropertyValue("color"),e.beginPath();let h=new J(this.zoom,this.width,this.fftSize),c=d=>(this.spectrum[h.screenBinToFftBin(d)]-n)*a;if(h.visibleBins<=t){let d=u=>h.binNumberToCenterCoord(u);e.moveTo(d(h.leftBin-1),c(h.leftBin-1));for(let u=0;u<h.visibleBins+1;++u)e.lineTo(d(h.leftBin+u),c(h.leftBin+u))}else for(let d=0;d<t;++d){let u=h.leftCoordToBinNumber(d),g=h.leftCoordToBinNumber(d+1),f=c(u);for(let k=u+1;k<g;++k)f=Math.min(f,c(k));d==0?e.moveTo(d,f):e.lineTo(d,f)}e.stroke()}onClick(e){let i=new J(this.zoom,this.width,this.fftSize).unzoomed(e.offsetX/this.offsetWidth);this.dispatchEvent(new ct({fraction:i,target:"scope"})),e.preventDefault()}getContext(){if(this.context)return this.context;if(this.canvas)return this.canvas.width=this.fftSize,this.canvas.height=this.maxDecibels-this.minDecibels,this.context=this.canvas.getContext("2d"),this.context}};dt([l({type:Number,reflect:!0,attribute:"min-decibels"}),ut("design:type",Number)],ye.prototype,"minDecibels",void 0);dt([l({type:Number,reflect:!0,attribute:"max-decibels"}),ut("design:type",Number)],ye.prototype,"maxDecibels",void 0);dt([l({type:Number,reflect:!0}),ut("design:type",Number)],ye.prototype,"fftSize",void 0);dt([l({attribute:!1}),ut("design:type",typeof(on=typeof F<"u"&&F)=="function"?on:Object)],ye.prototype,"zoom",void 0);dt([y("#scope"),ut("design:type",typeof(an=typeof HTMLCanvasElement<"u"&&HTMLCanvasElement)=="function"?an:Object)],ye.prototype,"canvas",void 0);ye=dt([S("rr-scope-line"),ut("design:paramtypes",[])],ye);var Ce=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},Fe=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},hn,ln,ve=class extends b{static get styles(){return[x`
        canvas {
          color: var(--rr-captions-color, rgba(255, 255, 255, 0.5));
          width: 100%;
          height: 100%;
        }
      `]}render(){return p`<canvas id="canvas"></canvas>`}constructor(){super(),this.centerFrequency=0,this.frequencyScale=1,this.minDecibels=-100,this.maxDecibels=-30,this.fftSize=2048,this.zoom=H,this.resizeObserver=new ResizeObserver(()=>this.redraw())}connectedCallback(){super.connectedCallback(),this.resizeObserver?.disconnect(),this.resizeObserver.observe(this)}disconnectedCallback(){super.disconnectedCallback(),this.resizeObserver?.disconnect()}firstUpdated(e){super.firstUpdated(e),this.redraw()}updated(e){super.updated(e),!(e.size==0||e.size==1&&e.has("lines"))&&this.redraw()}redraw(){let e=this.getContext();if(!e)return;let t=e.canvas;t.width!=t.offsetWidth&&(t.width=this.offsetWidth),t.height!=t.offsetHeight&&(t.height=this.offsetHeight);let i=t.width,s=t.height,n=16,o=24,a=getComputedStyle(e.canvas).getPropertyValue("color"),h=this.computeLines(i-o,s-n);e.clearRect(0,0,i,s),e.save(),e.fillStyle=a;for(let{position:c,value:d,horizontal:u}of h){let[g,f]=[o+c*(i-o),n+c*(s-n)],k=String(u?d:d/(this.frequencyScale||1));if(u){e.textBaseline="middle",e.textAlign="right",g=o-2;let V=e.measureText(k);f-V.actualBoundingBoxAscent<n&&(f=V.actualBoundingBoxAscent+n),f+V.actualBoundingBoxDescent>s&&(f=s-V.actualBoundingBoxDescent)}else{e.textBaseline="bottom",e.textAlign="center",f=n-2;let V=e.measureText(k);g-V.actualBoundingBoxLeft<o&&(g=V.actualBoundingBoxLeft+o),g+V.actualBoundingBoxRight>i&&(g=i-V.actualBoundingBoxRight)}e.fillText(k,g,f)}e.restore(),e.save(),e.strokeStyle=a,e.beginPath();for(let{position:c,horizontal:d}of h)if(d){let u=n+c*(s-n);e.moveTo(o,u),e.lineTo(i,u)}else{let u=o+c*(i-o);e.moveTo(u,n),e.lineTo(u,s)}e.stroke(),e.restore()}getContext(){if(this.context)return this.context;if(this.canvas)return this.context=this.canvas.getContext("2d"),this.context}computeLines(e,t){let i=[];if(this.minDecibels!==void 0&&this.maxDecibels!==void 0&&i.push(...cn(this.minDecibels,this.maxDecibels,20,25,t,Et.Descending,Tt.Horizontal,[1,2,3,5,6,10])),this.bandwidth!==void 0){let s=new J(this.zoom,1,this.fftSize,this.centerFrequency,this.bandwidth);i.push(...cn(s.leftFrequency,s.rightFrequency,50,80,e,Et.Ascending,Tt.Vertical))}else{let s=this.zoom.zoomed(.5);s>=0&&s<=1&&i.push({value:this.centerFrequency,position:s,horizontal:!1})}return i}};Ce([l({type:Number,reflect:!0}),Fe("design:type",Number)],ve.prototype,"bandwidth",void 0);Ce([l({type:Number,reflect:!0,attribute:"center-frequency"}),Fe("design:type",Number)],ve.prototype,"centerFrequency",void 0);Ce([l({type:Number,reflect:!0,attribute:"frequency-scale"}),Fe("design:type",Number)],ve.prototype,"frequencyScale",void 0);Ce([l({type:Number,reflect:!0,attribute:"min-decibels"}),Fe("design:type",Number)],ve.prototype,"minDecibels",void 0);Ce([l({type:Number,reflect:!0,attribute:"max-decibels"}),Fe("design:type",Number)],ve.prototype,"maxDecibels",void 0);Ce([l({type:Number,reflect:!0}),Fe("design:type",Number)],ve.prototype,"fftSize",void 0);Ce([l({attribute:!1}),Fe("design:type",typeof(hn=typeof F<"u"&&F)=="function"?hn:Object)],ve.prototype,"zoom",void 0);Ce([y("#canvas"),Fe("design:type",typeof(ln=typeof HTMLCanvasElement<"u"&&HTMLCanvasElement)=="function"?ln:Object)],ve.prototype,"canvas",void 0);ve=Ce([S("rr-scope-background"),Fe("design:paramtypes",[])],ve);var Et;(function(r){r[r.Ascending=0]="Ascending",r[r.Descending=1]="Descending"})(Et||(Et={}));var Tt;(function(r){r[r.Horizontal=0]="Horizontal",r[r.Vertical=1]="Vertical"})(Tt||(Tt={}));function cn(r,e,t,i,s,n,o,a=[1,2,5,10]){let h=e-r,c=Math.pow(10,Math.floor(Math.log10(h/2))),d=Hs(t/s,i/s,h,c,a),u=o==Tt.Horizontal,g=[],f=r;for(f%d!=0&&(f+=d-f%d);f<=e;){let k=n==Et.Ascending?(f-r)/h:(e-f)/h;g.push({position:k,value:f,horizontal:u}),f+=d}return g}function Hs(r,e,t,i,s){let n=t*r/i,o=t*e/i,a=(n+o)/2;if(o<s[0])return Hs(r,e,t,i/10,s);if(n>s[s.length-1])return Hs(r,e,t,i*10,s);let h=s[0],c=Math.abs(h-a),d=h>=n&&h<=o;for(let u=1;u<s.length;++u){let g=s[u]>=n&&s[u]<=o;if(d&&!g)continue;let f=Math.abs(s[u]-a);f<c&&(h=s[u],c=f,d=g)}return h*i}var De=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},ke=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},dn,un,te=class extends b{constructor(){super(...arguments),this.centerFrequency=0,this.frequencyScale=1,this.minDecibels=-100,this.maxDecibels=-30,this.fftSize=2048,this.zoom=H}static get styles(){return[x`
        :host {
          display: flex;
          flex-direction: column;
          box-sizing: border-box;
          background: black;
          position: relative;

          --top-caption-margin: 16px;
          --left-caption-margin: 24px;
        }

        #container {
          position: relative;
          width: 100%;
          height: 100%;
        }

        #background {
          position: absolute;
          top: 0;
          left: 0;
          width: 100%;
          height: 100%;
        }

        #line {
          position: absolute;
          top: var(--top-caption-margin);
          left: var(--left-caption-margin);
          width: calc(100% - var(--left-caption-margin));
          height: calc(100% - var(--top-caption-margin));
        }
      `]}render(){return p`<div id="container">
      <rr-scope-background
        id="background"
        .centerFrequency=${this.centerFrequency}
        .bandwidth=${this.bandwidth}
        .frequencyScale=${this.frequencyScale}
        .minDecibels=${this.minDecibels}
        .maxDecibels=${this.maxDecibels}
        .fftSize=${this.fftSize}
        .zoom=${this.zoom}
      ></rr-scope-background>
      <rr-scope-line
        id="line"
        .minDecibels=${this.minDecibels}
        .maxDecibels=${this.maxDecibels}
        .fftSize=${this.fftSize}
        .zoom=${this.zoom}
      ></rr-scope-line>
    </div> `}addFloatSpectrum(e){e.length!=this.fftSize&&(this.fftSize=e.length),this.line?.addFloatSpectrum(e)}};De([l({type:Number,reflect:!0}),ke("design:type",Number)],te.prototype,"bandwidth",void 0);De([l({type:Number,reflect:!0,attribute:"center-frequency"}),ke("design:type",Number)],te.prototype,"centerFrequency",void 0);De([l({type:Number,reflect:!0,attribute:"frequency-scale"}),ke("design:type",Number)],te.prototype,"frequencyScale",void 0);De([l({type:Number,reflect:!0,attribute:"min-decibels"}),ke("design:type",Number)],te.prototype,"minDecibels",void 0);De([l({type:Number,reflect:!0,attribute:"max-decibels"}),ke("design:type",Number)],te.prototype,"maxDecibels",void 0);De([l({type:Number,reflect:!0}),ke("design:type",Number)],te.prototype,"fftSize",void 0);De([l({attribute:!1}),ke("design:type",typeof(dn=typeof F<"u"&&F)=="function"?dn:Object)],te.prototype,"zoom",void 0);De([y("#line"),ke("design:type",typeof(un=typeof ye<"u"&&ye)=="function"?un:Object)],te.prototype,"line",void 0);te=De([S("rr-scope")],te);function xo(r,e,t,i){let s=new Array(256),n=s.length;for(let o=0;o<n;++o){let a=o/(n-1),h=Math.pow(a,i),c=2*Math.PI*(r/3+e*a),d=t*h*(1-h)/2,u=Math.cos(c),g=Math.sin(c),f=h+d*(-.14861*u+1.78277*g),k=h+d*(-.29227*u-.90649*g),V=h+d*1.97294*u;s[o]=[Math.floor(Math.max(0,Math.min(255,256*f))),Math.floor(Math.max(0,Math.min(255,256*k))),Math.floor(Math.max(0,Math.min(255,256*V)))]}return s}var pt=xo(2,1,3,1);function So(){let r=[.13572138,4.6153926,-42.66032258,132.13108234,-152.94239396,59.28637943],e=[.09140261,2.19418839,4.84296658,-14.18503333,4.27729857,2.82956604],t=[.1066733,12.64194608,-60.58204836,110.36276771,-89.90310912,27.34824973],i=(o,a)=>o[0]*a[0]+o[1]*a[1]+o[2]*a[2]+o[3]*a[3]+o[4]*a[4]+o[5]*a[5],s=new Array(256),n=s.length;for(let o=0;o<n;++o){let a=o/255,h=[1,a,a*a,a*a*a,a*a*a*a,a*a*a*a*a];s[o]=[Math.floor(Math.max(0,Math.min(255,255*i(h,r)))),Math.floor(Math.max(0,Math.min(255,255*i(h,e)))),Math.floor(Math.max(0,Math.min(255,255*i(h,t))))]}return s}var Y0=So();var $i=class{constructor(){this.palette=pt;this.images=[]}addFloatSpectrum(e,t,i,s,n){let o=e.length;if(this.prepareImageStack(o),s!==void 0&&n!==void 0){if(s!==this.frequency&&this.frequency!==void 0){let c=(s-this.frequency)/n;this.images.map(d=>d.scroll(c))}this.frequency=s}let a=this.images.map(c=>c.startRow(o,t,i)),h=o/2;for(let c=0;c<o;++c)a.map(d=>d.addBin(e[(c+h)%o]))}draw(e,t){let i=t.level*e.canvas.offsetWidth;(this.images.find(n=>n.width>=i)||this.images[this.images.length-1])?.draw(e,t)}prepareImageStack(e){let t=this.images[this.images.length-1];if((t?.width||0)==e)return;let s=[1024,2048,8192,32768].filter(a=>a<e);s.push(e);let n=0,o=0;for(;n<s.length||o<this.images.length;){let a=s[n],h=this.images[o]?.width;if(a===void 0||a>h){this.images.splice(o,1);continue}(h===void 0||a<h)&&this.images.splice(o,0,t?.resizeTo(a)||new js(a,this.palette)),++n,++o}}},js=class r{constructor(e,t){this.width=e;this.palette=t;this.scrollError=0;this.height=screen.height,this.data=new Uint8ClampedArray(4*this.width*(this.height+1)),this.xOffset=0,this.yOffset=0}startRow(e,t,i){return this.deltaY(-1),new Vs(this.data,(this.xOffset+this.yOffset*this.width)*4,e/this.width,t,i,this.palette)}draw(e,t){let i=new J(t,this.width,this.width);e.canvas.width!=i.visibleBins&&(e.canvas.width=i.visibleBins),e.canvas.height!=e.canvas.offsetHeight&&(e.canvas.height=e.canvas.offsetHeight);let s=Math.min(this.height-this.yOffset,e.canvas.height),n=(this.xOffset+this.yOffset*this.width)*4,o=n+s*this.width*4;e.putImageData(new ImageData(this.data.subarray(n,o),this.width),-i.leftBin,0);let a=e.canvas.height-s;if(a<=0)return;let h=(this.xOffset+a*this.width)*4;e.putImageData(new ImageData(this.data.subarray(this.xOffset*4,h),this.width),-i.leftBin,s)}scroll(e){if(e>=1||e<=-1){this.data.fill(0),this.xOffset=0,this.yOffset=0,this.scrollError=0;return}e+=this.scrollError;let t=Math.round(this.width*e);if(this.scrollError=e-t/this.width,t==0)return;this.deltaX(t);let i=t>0?-t:0,s=t>0?0:-t;for(let n=0;n<=this.height;++n){let o=n*this.width+this.xOffset;this.data.fill(0,(o+i)*4,(o+s)*4)}}resizeTo(e){let t=new OffscreenCanvas(this.width,this.height);t.getContext("2d").putImageData(new ImageData(this.data.subarray(this.xOffset*4,(this.xOffset+this.height*this.width)*4),this.width),0,0);let n=new OffscreenCanvas(e,this.height).getContext("2d");n.drawImage(t,0,0,e,this.height);let o=new r(e,this.palette);return o.data.set(n.getImageData(0,0,e,this.height).data),o.xOffset=0,o.yOffset=this.yOffset,o.scrollError=this.scrollError,o}deltaX(e){let t=this.xOffset+e,i=0;if(t<0){let s=this.height*this.width*4;for(this.data.copyWithin(s+this.xOffset*4,this.xOffset*4,this.width*4);t<0;)t+=this.width,i--}if(t>=this.width){let s=this.height*this.width*4;for(this.data.copyWithin(0,s,s+this.xOffset*4);t>=this.width;)t-=this.width,i++}this.xOffset=t,i!=0&&this.deltaY(i)}deltaY(e){let t=this.yOffset+e;for(;t<0;)t+=this.height;for(;t>=this.height;)t-=this.height;this.yOffset=t}},Vs=class{constructor(e,t,i,s,n,o){this.data=e;this.offset=t;this.ratio=i;this.palette=o;this.p=0;this.value=0;this.sub=s,this.mul=256/(n-s)}addBin(e){if((this.p==0||e>this.value)&&(this.value=e),this.p++,this.p<this.ratio)return;let t=Math.max(0,Math.min(255,Math.floor(this.mul*(this.value-this.sub)))),i=this.palette[isNaN(t)?0:t];this.data[this.offset++]=i[0],this.data[this.offset++]=i[1],this.data[this.offset++]=i[2],this.data[this.offset++]=255,this.p=0}};var Pe=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},qe=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},pn,fn,ie=class extends b{static get styles(){return[x`
        #waterfall {
          width: 100%;
          height: 100%;
        }
      `]}render(){return p`<canvas id="waterfall"></canvas>`}constructor(){super(),this.minDecibels=-100,this.maxDecibels=-30,this.palette=pt,this.fftSize=2048,this.zoom=H,this.draggable=!1,this.image=new $i,this.addEventListener("pointerdown",e=>this.onPointerDown(e))}firstUpdated(e){super.firstUpdated(e),this.dragController=new U(new Zs(this))}updated(e){super.updated(e),e.has("zoom")&&this.redraw()}addFloatSpectrum(e,t){this.image.addFloatSpectrum(t,this.minDecibels,this.maxDecibels,e,this.bandwidth),this.redraw()}redraw(){let e=this.getContext();e&&this.image.draw(e,this.zoom)}getContext(){return this.context?this.context:this.canvas?(this.context=this.canvas.getContext("2d"),new ResizeObserver(()=>this.redraw()).observe(this.canvas),this.context):void 0}onPointerDown(e){this.draggable&&this.dragController?.startDragging(e)}};Pe([l({type:Number,reflect:!0,attribute:"min-decibels"}),qe("design:type",Number)],ie.prototype,"minDecibels",void 0);Pe([l({type:Number,reflect:!0,attribute:"max-decibels"}),qe("design:type",Number)],ie.prototype,"maxDecibels",void 0);Pe([l({attribute:!1}),qe("design:type",Object)],ie.prototype,"palette",void 0);Pe([l({type:Number,reflect:!0}),qe("design:type",Number)],ie.prototype,"fftSize",void 0);Pe([l({attribute:!1}),qe("design:type",typeof(pn=typeof F<"u"&&F)=="function"?pn:Object)],ie.prototype,"zoom",void 0);Pe([l({type:Number,reflect:!0}),qe("design:type",Number)],ie.prototype,"bandwidth",void 0);Pe([l({type:Boolean,reflect:!0}),qe("design:type",Boolean)],ie.prototype,"draggable",void 0);Pe([y("#waterfall"),qe("design:type",typeof(fn=typeof HTMLCanvasElement<"u"&&HTMLCanvasElement)=="function"?fn:Object)],ie.prototype,"canvas",void 0);ie=Pe([S("rr-waterfall"),qe("design:paramtypes",[])],ie);var Zs=class{constructor(e){this.waterfall=e,this.fraction=0}startDrag(){this.fraction=0,this.waterfall.dispatchEvent(new Qe({fraction:0,target:"waterfall",operation:"start"}))}drag(e,t){this.fraction=e/(this.waterfall.clientWidth*this.waterfall.zoom.level),this.waterfall.dispatchEvent(new Qe({fraction:this.fraction,target:"waterfall"}))}finishDrag(){this.waterfall.dispatchEvent(new Qe({fraction:this.fraction,target:"waterfall",operation:"finish"}))}cancelDrag(){this.waterfall.dispatchEvent(new Qe({fraction:0,target:"waterfall",operation:"cancel"}))}onClick(e){let i=new J(this.waterfall.zoom,this.waterfall.offsetWidth,this.waterfall.fftSize).unzoomed(e.offsetX/this.waterfall.offsetWidth);this.waterfall.dispatchEvent(new ct({fraction:i,target:"waterfall"})),e.preventDefault()}};var _e=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},Be=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},mn,gn,bn,wn,yn,xe=class extends b{constructor(){super(...arguments),this.minDecibels=-100,this.maxDecibels=-30,this.palette=pt}static get styles(){return[x`
        :host {
          position: relative;
          display: flex;
          flex-direction: row;
          align-items: stretch;
        }

        #palette {
          flex: 1;
          height: 24px;
          min-width: ${1.25*150}px;
        }

        @media (max-width: 375px) {
          #palette {
            min-width: ${150}px;
          }
        }

        #min,
        #max {
          width: 7ex;
          align-content: center;
        }

        #min {
          text-align: right;
          padding-right: 8px;
        }

        #max {
          text-align: left;
          padding-left: 8px;
        }

        #minThumb,
        #maxThumb {
          position: absolute;
          cursor: ew-resize;
          box-sizing: border-box;
          width: 8px;
          height: 24px;
          background: lightgray;
          border: 1px outset;
        }

        #minThumb {
          border-radius: 4px 0 0 4px;
        }

        #maxThumb {
          border-radius: 0 4px 4px 0;
        }

        .touchArea {
          position: absolute;
          top: -5px;
          bottom: -5px;
          left: -15px;
          right: -15px;
        }
      `]}render(){return p` <input
        id="min"
        type="text"
        .value=${ft(this.minDecibels)}
        @focus=${this.onMinFocus}
        @blur=${this.onMinBlur}
        @change=${this.onMinChange}
      />
      <canvas id="palette" width="256" height="24"></canvas>
      <input
        id="max"
        type="text"
        .value=${ft(this.maxDecibels)}
        @focus=${this.onMaxFocus}
        @blur=${this.onMaxBlur}
        @change=${this.onMaxChange}
      />
      <div id="minThumb" @pointerdown=${this.onMinPointerDown}>
        <div class="touchArea"></div>
      </div>
      <div id="maxThumb" @pointerdown=${this.onMaxPointerDown}>
        <div class="touchArea"></div>
      </div>`}firstUpdated(e){super.firstUpdated(e),this.minDragController=new U(new Ri("min",this,this.paletteBox),0),this.maxDragController=new U(new Ri("max",this,this.paletteBox),0),new ResizeObserver(()=>this.repaintPalette()).observe(document.body),this.repaintPalette()}updated(e){super.updated(e),this.repaintPalette()}repaintPalette(){let e=this.getContext();if(e){for(let t=0;t<e.canvas.width;++t){let s=255*(t*150/255+-150-this.minDecibels)/(this.maxDecibels-this.minDecibels);s<0&&(s=0),s>255&&(s=255),s=Math.floor(s),e.fillStyle=Qs(this.palette[s]),e.fillRect(t,0,1,24)}this.minBox&&(this.minBox.style.backgroundColor=Qs(this.palette[0]),this.minBox.style.color=vn(this.palette[0])?"white":"black"),this.maxBox&&(this.maxBox.style.backgroundColor=Qs(this.palette[255]),this.maxBox.style.color=vn(this.palette[255])?"white":"black"),this.minThumb&&this.paletteBox&&(this.minThumb.style.right=(this.minDecibels-0)*this.paletteBox.offsetWidth/-150+this.paletteBox.offsetLeft+"px"),this.maxThumb&&this.paletteBox&&(this.maxThumb.style.left=(this.maxDecibels- -150)*this.paletteBox.offsetWidth/150+this.paletteBox.offsetLeft+"px")}}getContext(){if(this.context)return this.context;if(this.paletteBox)return this.context=this.paletteBox.getContext("2d"),this.context}onMinFocus(e){let t=e.target;t.value=Gs(this.minDecibels)}onMinBlur(e){let t=e.target;t.value=ft(this.minDecibels)}onMinChange(e){let t=e.target,i=t.value;i.endsWith("dB")&&(i=i.substring(0,i.length-2).trim());let s=Number(i);isNaN(s)?t.value=ft(this.minDecibels):xn(s,this)}onMaxFocus(e){let t=e.target;t.value=Gs(this.maxDecibels)}onMaxBlur(e){let t=e.target;t.value=ft(this.maxDecibels)}onMaxChange(e){let t=e.target,i=t.value;i.endsWith("dB")&&(i=i.substring(0,i.length-2).trim());let s=Number(i);isNaN(s)?t.value=ft(this.maxDecibels):Sn(s,this)}onMinPointerDown(e){this.minDragController?.startDragging(e)}onMaxPointerDown(e){this.maxDragController?.startDragging(e)}};_e([l({type:Number,reflect:!0,attribute:"min-decibels"}),Be("design:type",Number)],xe.prototype,"minDecibels",void 0);_e([l({type:Number,reflect:!0,attribute:"max-decibels"}),Be("design:type",Number)],xe.prototype,"maxDecibels",void 0);_e([l({attribute:!1}),Be("design:type",Object)],xe.prototype,"palette",void 0);_e([y("#min"),Be("design:type",typeof(mn=typeof HTMLElement<"u"&&HTMLElement)=="function"?mn:Object)],xe.prototype,"minBox",void 0);_e([y("#max"),Be("design:type",typeof(gn=typeof HTMLElement<"u"&&HTMLElement)=="function"?gn:Object)],xe.prototype,"maxBox",void 0);_e([y("#palette"),Be("design:type",typeof(bn=typeof HTMLCanvasElement<"u"&&HTMLCanvasElement)=="function"?bn:Object)],xe.prototype,"paletteBox",void 0);_e([y("#minThumb"),Be("design:type",typeof(wn=typeof HTMLElement<"u"&&HTMLElement)=="function"?wn:Object)],xe.prototype,"minThumb",void 0);_e([y("#maxThumb"),Be("design:type",typeof(yn=typeof HTMLElement<"u"&&HTMLElement)=="function"?yn:Object)],xe.prototype,"maxThumb",void 0);xe=_e([S("rr-decibel-range")],xe);function Qs(r){return`rgb(${r[0]}, ${r[1]}, ${r[2]})`}function vn(r){return Math.max(r[0],r[1],r[2])<96}var Ri=class{constructor(e,t,i){this.type=e,this.range=t,this.box=i,this.startDb=0}startDrag(){this.startDb=this.type==="min"?this.range.minDecibels:this.range.maxDecibels}drag(e,t){let i=e/this.box.offsetWidth;this.changeDb(this.startDb+i*150)}finishDrag(){}cancelDrag(){this.changeDb(this.startDb)}onClick(){}changeDb(e){this.type=="min"?xn(e,this.range):Sn(e,this.range)}};function xn(r,e){r=Math.round(r),r<-150&&(r=-150),r>0&&(r=0),r>e.maxDecibels-6&&(r=e.maxDecibels-6),e.minDecibels=r,e.dispatchEvent(new _t({min:r}))}function Sn(r,e){r=Math.round(r),r<-150&&(r=-150),r>0&&(r=0),r<e.minDecibels+6&&(r=e.minDecibels+6),e.maxDecibels=r,e.dispatchEvent(new _t({max:r}))}function ft(r){return Gs(r)+" dB"}function Gs(r){return String(r)}var Xe=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},mt=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},Mn,ze=class extends b{constructor(){super(...arguments),this.draggablePoint=!1,this.draggableLeft=!1,this.draggableRight=!1,this.fftSize=2048,this.zoom=H}static get styles(){return[x`
        :host {
          pointer-events: none;
        }

        .handle {
          pointer-events: all;
        }

        #point,
        #band,
        .handle {
          position: absolute;
          top: 0;
          bottom: 0;
        }

        #point {
          width: 2px;
          background: var(--rr-highlight-color, rgba(255, 255, 0, 0.25));
        }

        #band {
          background: var(--rr-highlight-area-color, rgba(255, 255, 255, 0.25));
        }

        .handle {
          width: 4px;
          cursor: ew-resize;
        }

        #pointHandle {
          cursor: col-resize;
        }

        #pointHandle:hover {
          background: var(--rr-highlight-handle-color, rgba(255, 255, 0, 1));
        }

        #leftBandHandle:hover,
        #rightBandHandle:hover {
          background: var(
            --rr-highlight-area-handle-color,
            rgba(255, 255, 255, 1)
          );
        }

        .touchArea {
          position: absolute;
          top: 0;
          bottom: 0;
          left: -10px;
          right: -10px;
        }
      `]}render(){return p`${this.renderBand()}${this.renderPoint()}`}renderPoint(){if(this.selection?.point===void 0)return m;let t=new J(this.zoom,this.offsetWidth,this.fftSize).zoomed(this.selection.point);return t<0||t>1?m:p`<div id="point" style="left:calc(${100*t}% - 1px)"></div>
      ${this.draggablePoint?p`<div
            id="pointHandle"
            class="handle"
            style="left:calc(${100*t}% - 2px)"
            @pointerdown=${this.onPointPointerDown}
          >
            <div class="touchArea"></div>
          </div>`:m}`}renderBand(){if(this.selection?.band===void 0)return m;let e=new J(this.zoom,this.offsetWidth,this.fftSize),t=e.zoomed(this.selection.band.left),i=e.zoomed(this.selection.band.right);if(t>1||i<0)return m;let s=Math.max(0,t),n=Math.min(i,1);return p`<div
        id="band"
        style="left:${100*s}%;width:${100*(n-s)}%"
      ></div>
      ${this.draggableLeft&&t==s?p`<div
            id="leftBandHandle"
            class="handle"
            style="left:calc(${100*t}% - 2px)"
            @pointerdown=${this.onLeftPointerDown}
          >
            <div class="touchArea"></div>
          </div>`:m}${this.draggableRight&&i==n?p`<div
            id="rightBandHandle"
            class="handle"
            style="left:calc(${100*i}% - 2px)"
            @pointerdown=${this.onRightPointerDown}
          >
            <div class="touchArea"></div>
          </div>`:m}`}firstUpdated(e){super.firstUpdated(e),this.pointDragController=new U(new At("point",this),0),this.leftDragController=new U(new At("start",this),0),this.rightDragController=new U(new At("end",this),0)}onPointPointerDown(e){this.pointDragController?.startDragging(e)}onLeftPointerDown(e){this.leftDragController?.startDragging(e)}onRightPointerDown(e){this.rightDragController?.startDragging(e)}};Xe([l({type:Boolean,reflect:!0,attribute:"draggable-point"}),mt("design:type",Boolean)],ze.prototype,"draggablePoint",void 0);Xe([l({type:Boolean,reflect:!0,attribute:"draggable-left"}),mt("design:type",Boolean)],ze.prototype,"draggableLeft",void 0);Xe([l({type:Boolean,reflect:!0,attribute:"draggable-right"}),mt("design:type",Boolean)],ze.prototype,"draggableRight",void 0);Xe([l({type:Number,reflect:!0}),mt("design:type",Number)],ze.prototype,"fftSize",void 0);Xe([l({attribute:!1}),mt("design:type",typeof(Mn=typeof F<"u"&&F)=="function"?Mn:Object)],ze.prototype,"zoom",void 0);Xe([l({attribute:!1}),mt("design:type",Object)],ze.prototype,"selection",void 0);ze=Xe([S("rr-highlight")],ze);var At=class{constructor(e,t){this.type=e,this.highlight=t}startDrag(){this.original=this.highlight.selection}drag(e,t){let i=this.highlight.zoom===void 0?1:this.highlight.zoom.level,s=this.getFraction();s!==void 0&&(s+=e/(this.highlight.offsetWidth*i),s<0&&(s=0),s>1&&(s=1),this.highlight.dispatchEvent(this.getEvent(s)))}finishDrag(){}cancelDrag(){let e=this.getFraction();e!==void 0&&this.highlight.dispatchEvent(this.getEvent(e))}onClick(){}getFraction(){return this.type=="point"?this.original?.point:this.type=="start"?this.original?.band?.left:this.original?.band?.right}getEvent(e){return new Mi(this.type=="point"?{fraction:e}:this.type=="start"?{startFraction:e}:{endFraction:e})}};var Ys=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},Cn=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},$n,Rn,Ci=class extends b{constructor(){super(...arguments),this.zoom=H}static get styles(){return[Y,x`
        :host {
          display: flex;
          flex-direction: row;
          width: 100%;
        }

        #scroll {
          flex: 1;
          display: flex;
          flex-direction: row;
          border: solid ButtonBorder;
          border-width: 1px 0 1px 0;
        }

        #thumb {
          flex: 1;
        }

        #left,
        #right {
          background: color-mix(in srgb, ButtonFace, lightgray 35%);
        }

        #thumb {
          background: lightgray;
          border: 1px outset;
        }
      `]}render(){return p`<button @click=${this.onClickButtonLeft}>
        ${Br}
      </button>
      <div id="scroll">
        <div
          id="left"
          style="width: ${this.zoom?100*this.zoom.leftFraction:0}%"
          @click=${this.onClickAreaLeft}
        ></div>
        <div id="thumb" @pointerdown=${this.onPointerDown}></div>
        <div
          id="right"
          style="width: ${this.zoom?100*(1-this.zoom.rightFraction):0}%"
          @click=${this.onClickAreaRight}
        ></div>
      </div>
      <button @click=${this.onClickButtonRight}>${zr}</button>`}firstUpdated(e){super.firstUpdated(e),this.dragController=new U(new Xs(this,this.scrollBox),0)}onClickButtonLeft(){this.moveZoom(-1/20)}onClickButtonRight(){this.moveZoom(1/20)}onClickAreaLeft(){this.moveZoom(-.6)}onClickAreaRight(){this.moveZoom(.6)}moveZoom(e){let t=this.zoom.withMovedCenter(e/this.zoom.level);this.zoom=t,this.dispatchEvent(new Ge(t))}onPointerDown(e){this.dragController?.startDragging(e)}};Ys([l({attribute:!1}),Cn("design:type",typeof($n=typeof F<"u"&&F)=="function"?$n:Object)],Ci.prototype,"zoom",void 0);Ys([y("#scroll"),Cn("design:type",typeof(Rn=typeof HTMLElement<"u"&&HTMLElement)=="function"?Rn:Object)],Ci.prototype,"scrollBox",void 0);Ci=Ys([S("rr-scrollbar")],Ci);var Xs=class{constructor(e,t){this.scrollbar=e,this.box=t,this.startZoom=H}startDrag(){this.startZoom=this.scrollbar.zoom}drag(e,t){let i=e/this.box.offsetWidth;this.moveZoom(i)}finishDrag(){}cancelDrag(){this.moveZoom(0)}onClick(){}moveZoom(e){let t=this.startZoom.withMovedCenter(e);this.scrollbar.zoom=t,this.scrollbar.dispatchEvent(new Ge(this.scrollbar.zoom))}};var Js=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},Dn=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},Fn,Fi=class extends b{constructor(){super(...arguments),this.zoom=H}static get styles(){return[Y,x`
        :host {
          display: flex;
          flex-direction: row;
        }

        #zoomInput {
          width: 6ex;
        }
      `]}render(){return p`<button @click=${this.onClickMinus}>${Or}</button>
      <input
        id="zoomInput"
        type="text"
        .value=${Ks(this.zoom.level)}
        @focus=${this.onZoomFocus}
        @blur=${this.onZoomBlur}
        @change=${this.onZoomChange}
      />
      <button @click=${this.onClickPlus}>${Lr}</button>`}onZoomFocus(e){let t=e.target;t.value=Pn(this.zoom.level)}onZoomBlur(e){let t=e.target;t.value=Ks(this.zoom.level)}onZoomChange(e){let t=e.target,i=t.value;i.endsWith("x")&&(i=i.substring(0,i.length-1));let s=Number(i);isNaN(s)?t.value=Ks(this.zoom.level):this.setZoom(s)}onClickMinus(){this.setZoom(this.zoom.level/Math.sqrt(2))}onClickPlus(){this.setZoom(this.zoom.level*Math.sqrt(2))}setZoom(e){Math.abs(e-Math.round(e))<.01&&(e=Math.round(e));let t=this.zoom;this.highlight?.point!==void 0?t=t.withLevelInContext(e,this.highlight.point):t=t.withLevel(e),this.zoom=t,this.dispatchEvent(new Ge(t))}};Js([l({attribute:!1}),Dn("design:type",typeof(Fn=typeof F<"u"&&F)=="function"?Fn:Object)],Fi.prototype,"zoom",void 0);Js([l({attribute:!1}),Dn("design:type",Object)],Fi.prototype,"highlight",void 0);Fi=Js([S("rr-zoombar")],Fi);function Ks(r){return Pn(r)+"x"}function Pn(r){return String(Math.round(r*100)/100)}var X=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},ee=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},qn,_n,En,L=class extends b{constructor(){super(...arguments),this.centerFrequency=0,this.frequencyScale=1,this.minDecibels=-100,this.maxDecibels=-30,this.fftSize=2048,this.zoom=H,this.highlightDraggablePoint=!1,this.highlightDraggableLeft=!1,this.highlightDraggableRight=!1,this.waterfallDraggable=!1}static get styles(){return[x`
        :host {
          display: flex;
          flex-direction: column;
          box-sizing: border-box;
          background: black;
          position: relative;

          --top-caption-margin: 16px;
          --left-caption-margin: 24px;
        }

        #view {
          display: flex;
          flex-direction: column;
          flex: 1;
          position: relative;
        }

        #controls {
          display: flex;
          flex-direction: row;
          flex-wrap: wrap;
        }

        #controls rr-decibel-range {
          flex: 1;
          max-width: 100%;
        }

        #zoomControls {
          display: flex;
          flex-direction: row;
          flex: 10;
        }

        #zoomControls rr-scrollbar {
          min-width: 300px;
        }

        @media (max-width: 415px) {
          #zoomControls rr-scrollbar {
            min-width: 260px;
          }
        }

        .box {
          position: relative;
          width: 100%;
          height: 0;
        }

        .box > * {
          position: absolute;
          top: 0;
          bottom: 0;
          left: 0;
          right: 0;
        }

        #scopeBox {
          flex: 1;
          max-height: 150px;
        }

        #waterfallBox {
          flex: 2;
        }

        #waterfallBox > * {
          margin-left: var(--left-caption-margin);
        }

        #highlight {
          position: absolute;
          left: var(--left-caption-margin);
          top: var(--top-caption-margin);
          right: 0;
          bottom: 0;
        }
      `]}render(){return p`<div id="view">
        <div id="scopeBox" class="box">
          <rr-scope
            id="scope"
            .minDecibels=${this.minDecibels}
            .maxDecibels=${this.maxDecibels}
            .centerFrequency=${this.centerFrequency}
            .bandwidth=${this.bandwidth}
            .frequencyScale=${this.frequencyScale}
            .fftSize=${this.fftSize}
            .zoom=${this.zoom}
          ></rr-scope>
        </div>
        <div id="waterfallBox" class="box">
          <rr-waterfall
            id="waterfall"
            .minDecibels=${this.minDecibels}
            .maxDecibels=${this.maxDecibels}
            .bandwidth=${this.bandwidth}
            .fftSize=${this.fftSize}
            .zoom=${this.zoom}
            .draggable=${this.waterfallDraggable}
          ></rr-waterfall>
        </div>
        <rr-highlight
          id="highlight"
          .selection=${this.highlight}
          .draggableLeft=${this.highlightDraggableLeft}
          .draggableRight=${this.highlightDraggableRight}
          .draggablePoint=${this.highlightDraggablePoint}
          .fftSize=${this.fftSize}
          .zoom=${this.zoom}
        ></rr-highlight>
      </div>
      <div id="controls">
        <rr-decibel-range
          .minDecibels=${this.minDecibels}
          .maxDecibels=${this.maxDecibels}
          @spectrum-decibel-range-changed=${this.onDecibelRangeChanged}
        ></rr-decibel-range>
        <div id="zoomControls">
          <rr-zoombar
            .zoom=${this.zoom}
            .highlight=${this.highlight}
            @spectrum-zoom=${this.onZoom}
          ></rr-zoombar>
          <rr-scrollbar
            .zoom=${this.zoom}
            @spectrum-zoom=${this.onZoom}
          ></rr-scrollbar>
        </div>
      </div>`}addFloatSpectrum(e,t){this.fftSize!=t.length&&(this.fftSize=t.length),this.scope?.addFloatSpectrum(t),this.waterfall?.addFloatSpectrum(e,t)}onZoom(e){this.zoom=e.detail}onDecibelRangeChanged(e){e.detail.min!==void 0&&(this.minDecibels=e.detail.min),e.detail.max!==void 0&&(this.maxDecibels=e.detail.max)}};X([l({type:Number,reflect:!0}),ee("design:type",Number)],L.prototype,"bandwidth",void 0);X([l({type:Number,reflect:!0,attribute:"center-frequency"}),ee("design:type",Number)],L.prototype,"centerFrequency",void 0);X([l({type:Number,reflect:!0,attribute:"frequency-scale"}),ee("design:type",Number)],L.prototype,"frequencyScale",void 0);X([l({type:Number,reflect:!0,attribute:"min-decibels"}),ee("design:type",Number)],L.prototype,"minDecibels",void 0);X([l({type:Number,reflect:!0,attribute:"max-decibels"}),ee("design:type",Number)],L.prototype,"maxDecibels",void 0);X([l({type:Number,reflect:!0}),ee("design:type",Number)],L.prototype,"fftSize",void 0);X([l({attribute:!1}),ee("design:type",typeof(qn=typeof F<"u"&&F)=="function"?qn:Object)],L.prototype,"zoom",void 0);X([l({attribute:!1}),ee("design:type",Object)],L.prototype,"highlight",void 0);X([l({attribute:!1}),ee("design:type",Boolean)],L.prototype,"highlightDraggablePoint",void 0);X([l({attribute:!1}),ee("design:type",Boolean)],L.prototype,"highlightDraggableLeft",void 0);X([l({attribute:!1}),ee("design:type",Boolean)],L.prototype,"highlightDraggableRight",void 0);X([l({attribute:!1}),ee("design:type",Boolean)],L.prototype,"waterfallDraggable",void 0);X([y("#scope"),ee("design:type",typeof(_n=typeof te<"u"&&te)=="function"?_n:Object)],L.prototype,"scope",void 0);X([y("#waterfall"),ee("design:type",typeof(En=typeof ie<"u"&&ie)=="function"?En:Object)],L.prototype,"waterfall",void 0);L=X([S("rr-spectrum")],L);var R=function(r,e,t,i){var s=arguments.length,n=s<3?e:i===null?i=Object.getOwnPropertyDescriptor(e,t):i,o;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(r,e,t,i);else for(var a=r.length-1;a>=0;a--)(o=r[a])&&(n=(s<3?o(n):s>3?o(e,t,n):o(e,t))||n);return s>3&&n&&Object.defineProperty(e,t,n),n},C=function(r,e){if(typeof Reflect=="object"&&typeof Reflect.metadata=="function")return Reflect.metadata(r,e)},Tn,An,kn,Bn,M=class extends b{static get styles(){return[Y,x`
        :host {
          height: 100%;
          display: flex;
          flex-direction: column;
          box-sizing: border-box;
          touch-action: none;
        }

        #spectrum {
          width: 100%;
          height: 0;
          flex: 1;
          margin: 0;
        }
      `]}render(){return p`<rr-spectrum
        id="spectrum"
        .minDecibels=${this.minDecibels}
        .maxDecibels=${this.maxDecibels}
        .centerFrequency=${this.frequency.center}
        .bandwidth=${this.bandwidth}
        .frequencyScale=${this.scale}
        .highlight=${{point:this.frequency.offset/this.bandwidth+.5,band:{left:(this.frequency.offset-this.frequency.leftBand)/this.bandwidth+.5,right:(this.frequency.offset+this.frequency.rightBand)/this.bandwidth+.5}}}
        .highlightDraggablePoint=${!0}
        .highlightDraggableLeft=${this.mode.scheme!="WBFM"&&this.mode.scheme!="USB"}
        .highlightDraggableRight=${this.mode.scheme!="WBFM"&&this.mode.scheme!="LSB"}
        .waterfallDraggable=${!0}
        @spectrum-tap=${this.onSpectrumTap}
        @spectrum-drag=${this.onSpectrumDrag}
        @spectrum-highlight-changed=${this.onSpectrumHighlightChanged}
        @spectrum-decibel-range-changed=${this.onDecibelRangeChanged}
      ></rr-spectrum>

      <rr-main-controls
        .position=${this.windowState.controls.position}
        .playing=${this.playing}
        .needsReload=${this.needsReload||this.errorState}
        .centerFrequency=${this.frequency.center}
        .tunedFrequency=${this.frequency.center+this.frequency.offset}
        .tuningStep=${this.tuningStep}
        .scale=${this.scale}
        .availableModes=${Je()}
        .scheme=${this.mode.scheme}
        .bandwidth=${q(this.mode).getBandwidth()}
        .stereo=${q(this.mode).getStereo()}
        .squelch=${q(this.mode).getSquelch()}
        .stereoStatus=${this.stereoStatus}
        .gain=${this.gain}
        .gainDisabled=${this.gainDisabled}
        @rr-start=${this.onStart}
        @rr-stop=${this.onStop}
        @rr-presets=${this.onPresets}
        @rr-settings=${this.onSettings}
        @rr-scale-changed=${this.onScaleChange}
        @rr-center-frequency-changed=${this.onCenterFrequencyChange}
        @rr-tuned-frequency-changed=${this.onTunedFrequencyChange}
        @rr-tuning-step-changed=${this.onTuningStepChange}
        @rr-scheme-changed=${this.onSchemeChange}
        @rr-bandwidth-changed=${this.onBandwidthChange}
        @rr-stereo-changed=${this.onStereoChange}
        @rr-squelch-changed=${this.onSquelchChange}
        @rr-gain-changed=${this.onGainChange}
        @rr-window-moved=${this.onWindowMoved}
      ></rr-main-controls>

      <rr-settings
        .closed=${!this.windowState.settings.open}
        .position=${this.windowState.settings.position}
        .playing=${this.playing}
        .sampleRate=${this.sampleRate}
        .ppm=${this.ppm}
        .fftSize=${this.fftSize}
        .fmDeemph=${this.fmDeemph}
        .biasTee=${this.biasTee}
        .lowFrequencyMethod=${this.lowFrequencyMethod}
        .performanceTradeoff=${this.performanceTradeoff}
        @rr-sample-rate-changed=${this.onSampleRateChange}
        @rr-ppm-changed=${this.onPpmChange}
        @rr-fft-size-changed=${this.onFftSizeChange}
        @rr-fm-deemph-changed=${this.onFmDeemphChange}
        @rr-bias-tee-changed=${this.onBiasTeeChange}
        @rr-low-frequency-method-changed=${this.onLowFrequencyMethodChange}
        @rr-performance-tradeoff-changed=${this.onPerformanceTradeoffChange}
        @rr-window-moved=${this.onWindowMoved}
        @rr-window-closed=${this.onWindowClosed}
      ></rr-settings>

      <rr-presets
        .closed=${!this.windowState.presets.open}
        .size=${this.windowState.presets.size}
        .position=${this.windowState.presets.position}
        .tunedFrequency=${this.frequency.center+this.frequency.offset}
        .tuningStep=${this.tuningStep}
        .scale=${this.scale}
        .availableModes=${Je()}
        .scheme=${this.mode.scheme}
        .bandwidth=${q(this.mode).getBandwidth()}
        .stereo=${q(this.mode).getStereo()}
        .squelch=${q(this.mode).getSquelch()}
        .gain=${this.gain}
        .presets=${this.presets}
        .sortColumn=${this.presetSortColumn}
        @rr-preset-selected=${this.onPresetSelected}
        @rr-presets-changed=${this.onPresetsChanged}
        @rr-presets-sorted=${this.onPresetsSorted}
        @rr-window-moved=${this.onWindowMoved}
        @rr-window-resized=${this.onWindowResized}
        @rr-window-closed=${this.onWindowClosed}
      ></rr-presets>`}constructor(){super(),this.availableModes=new Map(Je().map(e=>[e,Nt(e)])),this.sampleRate=1024e3,this.ppm=0,this.fftSize=2048,this.biasTee=!1,this.bandwidth=this.sampleRate,this.stereoStatus=!1,this.minDecibels=-90,this.maxDecibels=-20,this.playing=!1,this.errorState=!1,this.needsReload=!1,this.scale=1e3,this.frequency={center:885e5,offset:0,leftBand:75e3,rightBand:75e3},this.tuningStep=1e3,this.mode=this.availableModes.get("WBFM"),this.gain=null,this.gainDisabled=!1,this.lowFrequencyMethod={name:"default",channel:"Q",frequency:1e8,biasTee:!1},this.fmDeemph=50,this.performanceTradeoff="cpu",this.windowState={controls:{position:void 0},settings:{open:!1,position:void 0},presets:{open:!1,position:void 0,size:void 0}},this.presetSortColumn="frequency",this.presets=[],this.configProvider=Cr(),this.spectrumPool=new P(2,2048),this.spectrum=new oi,this.spectrum.size=this.fftSize,this.demodulator=new Wt(this.getDemodulatorOptions()),this.sampleCounter=new ni(20),this.radio=new ci(new bi(new wi),li.of(this.spectrum,this.demodulator,this.sampleCounter)),this.demodulator.setVolume(1),this.demodulator.setMode(this.mode),this.demodulator.addEventListener("stereo-status",e=>this.onStereoStatusEvent(e)),this.radio.addEventListener("radio",e=>this.onRadioEvent(e)),window.addEventListener("tallow-tune",e=>{let t=e.detail||{};if(typeof t.scheme=="string"){let i=this.availableModes.get(t.scheme);i!==void 0&&this.setMode(i)}typeof t.hz=="number"&&isFinite(t.hz)&&this.setTunedFrequency(t.hz)}),window.addEventListener("tallow-stop",()=>{this.radio.stop(),this.stopWakelock()}),window.addEventListener("tallow-start",()=>{this.bandwidth=this.radio.getSampleRate(),this.radio.start(),this.startWakelock()}),this.sampleCounter.addEventListener("sample-click",e=>this.onSampleClickEvent(e)),document.addEventListener("visibilitychange",()=>{this.wakelock&&document.visibilityState==="visible"&&this.startWakelock()})}getDemodulatorOptions(){let e=this.configProvider.get(),t=e.fmDeemph,i=e.performanceTradeoff,s=i==="latency",n=i==="quality";return{modeOptions:{AM:{downsamplerTaps:n?75:void 0,rfTaps:s?257:n?75:void 0,useFftFilter:s},CW:{downsamplerTaps:n?75:void 0,audioTaps:s?513:n?95:void 0,useFftFilter:s},NBFM:{downsamplerTaps:n?75:void 0,rfTaps:s?257:n?41:void 0,useFftFilter:s},USB:{downsamplerTaps:n?75:void 0,rfTaps:s?257:n?41:void 0,useFftFilter:s},LSB:{downsamplerTaps:n?75:void 0,rfTaps:s?257:n?75:void 0,useFftFilter:s},WBFM:{deemphasizerTc:t,downsamplerTaps:n?75:void 0,rfTaps:s||n?75:void 0,useFftFilter:s}}}}connectedCallback(){super.connectedCallback(),this.resizeObserver=new ResizeObserver(()=>this.onScreenResize()),this.resizeObserver.observe(document.body)}disconnectedCallback(){super.disconnectedCallback(),this.resizeObserver?.disconnect()}firstUpdated(e){super.firstUpdated(e),this.applyConfig()}applyConfig(){let e=this.configProvider.get();for(let t of this.availableModes.keys()){let i={...this.availableModes.get(t),...e.modes[t]};this.availableModes.set(t,i),t==e.mode&&this.setMode(i)}this.setLowFrequencyMethod(e.lowFrequencyMethod),this.setCenterFrequency(e.centerFrequency),this.setTunedFrequency(e.tunedFrequency),this.tuningStep=e.tuningStep,this.scale=e.frequencyScale,this.setGain(e.gain),this.setSampleRate(e.sampleRate),this.setPpm(e.ppm),this.setFftSize(e.fftSize),this.enableBiasTee(e.biasTee),this.fmDeemph=e.fmDeemph,this.performanceTradeoff=e.performanceTradeoff,this.minDecibels=e.minDecibels,this.maxDecibels=e.maxDecibels,this.presetSortColumn=e.presets.sortColumn,this.presets=e.presets.list,this.windowState=e.windows}isFrequencyValid(e){let t=e.offset-e.leftBand,i=e.offset+e.rightBand;return-this.bandwidth/2<=t&&i<=this.bandwidth/2}async startWakelock(){navigator.wakeLock&&(this.wakelock&&await this.wakelock.release(),this.wakelock=await navigator.wakeLock.request())}stopWakelock(){if(!this.wakelock)return;let e=this.wakelock;this.wakelock=void 0,e.release()}onSampleClickEvent(e){let t=this.spectrumPool.get(this.spectrum.size);this.spectrum.getSpectrum(t),this.spectrumView.addFloatSpectrum(this.spectrum.frequency(),t)}onStart(e){this.bandwidth=this.radio.getSampleRate(),this.radio.start(),this.startWakelock(),e.preventDefault()}onStop(e){this.radio.stop(),this.stopWakelock(),e.preventDefault()}onScreenResize(){this.requestUpdate()}onPresets(){this.changeWindowState(e=>e.presets.open=!0)}onSettings(){this.changeWindowState(e=>e.settings.open=!0)}changeWindowState(e){let t={...this.windowState};e(t),this.windowState=t,this.configProvider.update(i=>i.windows=this.windowState)}getWindowName(e){return e===this.mainControlsWindow?"controls":e===this.settingsWindow?"settings":e===this.presetsWindow?"presets":void 0}onWindowClosed(e){let t=this.getWindowName(e.target);if(t===void 0)return;let s=e.target?.closed;s!==void 0&&this.changeWindowState(n=>n[t].open=!s)}onWindowMoved(e){let t=this.getWindowName(e.target);if(t===void 0)return;let s=e.target?.position;s&&this.changeWindowState(n=>n[t].position=s)}onWindowResized(e){let t=this.getWindowName(e.target);if(t===void 0)return;let s=e.target?.size;s&&this.changeWindowState(n=>n[t].size=s)}onScaleChange(e){let i=e.target.scale;this.scale=i}onCenterFrequencyChange(e){let i=e.target.centerFrequency;this.setCenterFrequency(i)}setCenterFrequency(e){let t={...this.frequency,center:e,offset:this.frequency.center+this.frequency.offset-e};this.isFrequencyValid(t)||(t={...t,offset:0}),this.setFrequency(t)}onTunedFrequencyChange(e){let i=e.target.tunedFrequency;this.setTunedFrequency(i)}onTuningStepChange(e){let i=e.target.tuningStep;this.tuningStep=i,this.configProvider.update(s=>s.tuningStep=i)}setTunedFrequency(e){let t={...this.frequency,offset:e-this.frequency.center};this.isFrequencyValid(t)||(t={...t,center:t.center+t.offset,offset:0}),this.setFrequency(t)}setFrequency(e,t){if(e.center!=this.frequency.center||t){let i=e.center<288e5&&this.lowFrequencyMethod.name=="upconverter",s=i?this.lowFrequencyMethod.frequency:0;e.offset!=this.frequency.offset&&this.demodulator.expectFrequencyAndSetOffset(e.center+s,e.offset),this.radio.setFrequency(e.center+s),this.radio.enableBiasTee(this.biasTee||i&&this.lowFrequencyMethod.biasTee)}else e.offset!=this.frequency.offset&&this.demodulator.setFrequencyOffset(e.offset);this.frequency=e,window.dispatchEvent(new CustomEvent("tallow-freq",{detail:{hz:e.center+e.offset,center:e.center,scheme:this.mode.scheme}})),this.configProvider.update(i=>{i.centerFrequency=e.center,i.tunedFrequency=e.center+e.offset})}onSchemeChange(e){let i=e.target.scheme,s=this.availableModes.get(i);s!==void 0&&this.setMode(s)}onBandwidthChange(e){let i=e.target.bandwidth;this.setMode(q(this.mode).setBandwidth(i).mode)}onStereoChange(e){let i=e.target.stereo;this.setMode(q(this.mode).setStereo(i).mode)}onSquelchChange(e){let i=e.target.squelch;this.setMode(q(this.mode).setSquelch(i).mode)}setMode(e){this.demodulator.setMode(e),this.mode=e,this.availableModes.set(e.scheme,e),this.updateFrequencyBands(),this.configProvider.update(t=>{t.mode=e.scheme,t.modes[e.scheme]=e})}updateFrequencyBands(){let e=q(this.mode).getBandwidth(),t={...this.frequency};this.mode.scheme=="USB"?(t.leftBand=0,t.rightBand=e):this.mode.scheme=="LSB"?(t.leftBand=e,t.rightBand=0):t.leftBand=t.rightBand=e/2,this.isFrequencyValid(t)||(t={...t,center:t.center+t.offset,offset:0}),this.setFrequency(t)}onGainChange(e){let t=e.target;this.setGain(t.gain)}setGain(e){this.radio.setGain(e),this.gain=e,this.configProvider.update(t=>t.gain=e)}onSampleRateChange(e){let t=e.target;this.setSampleRate(t.sampleRate)}setSampleRate(e){this.sampleRate=e,this.radio.setSampleRate(e),this.configProvider.update(t=>t.sampleRate=e),!this.radio.isPlaying()&&(this.bandwidth=e,this.setTunedFrequency(this.frequency.center+this.frequency.offset))}onPpmChange(e){let t=e.target;this.setPpm(t.ppm)}setPpm(e){this.radio.setFrequencyCorrection(this.ppm),this.ppm=e,this.configProvider.update(t=>t.ppm=e)}onFftSizeChange(e){let t=e.target;this.setFftSize(t.fftSize)}setFftSize(e){this.fftSize=e,this.spectrum.size=e,this.configProvider.update(t=>t.fftSize=e)}onFmDeemphChange(e){let t=e.target;this.configProvider.update(i=>i.fmDeemph=t.fmDeemph),this.needsReload=!0}onPerformanceTradeoffChange(e){let t=e.target;this.configProvider.update(i=>i.performanceTradeoff=t.performanceTradeoff),this.needsReload=!0}onBiasTeeChange(e){let t=e.target;this.enableBiasTee(t.biasTee)}enableBiasTee(e){this.radio.enableBiasTee(e),this.biasTee=e,this.configProvider.update(t=>t.biasTee=e)}onLowFrequencyMethodChange(e){let t=e.target;this.setLowFrequencyMethod(t.lowFrequencyMethod)}setLowFrequencyMethod(e){let t=e.name!="directSampling"?N.Off:e.channel=="Q"?N.Q:N.I;this.radio.setDirectSamplingMethod(t),this.lowFrequencyMethod={...e},this.setFrequency({...this.frequency},!0),this.configProvider.update(i=>i.lowFrequencyMethod=e)}onPresetSelected(e){let t=e.target,i=t.selectedIndex;if(i===void 0)return;let s=t.presets[i];this.setTunedFrequency(s.tunedFrequency),this.scale=s.scale,this.tuningStep=s.tuningStep,this.setMode(q(s.scheme).setBandwidth(s.bandwidth).setStereo(s.stereo).setSquelch(s.squelch).mode),this.setGain(s.gain)}onPresetsChanged(e){let i=[...e.target.presets];this.presets=i,this.configProvider.update(s=>s.presets.list=i)}onPresetsSorted(e){let i=e.target.sortColumn;this.presetSortColumn=i,this.configProvider.update(s=>s.presets.sortColumn=i)}onSpectrumTap(e){this.setTunedFrequencyFraction(e.detail.fraction)}onSpectrumDrag(e){e.detail.operation=="start"?(this.centerFrequencyScroller?.cancel(),this.centerFrequencyScroller=new er(this.bandwidth,this.scale,this.frequency,t=>this.setFrequency(t))):e.detail.operation=="cancel"?(this.centerFrequencyScroller?.cancel(),this.centerFrequencyScroller=void 0):e.detail.operation=="finish"?(this.centerFrequencyScroller?.finish(),this.centerFrequencyScroller=void 0):this.centerFrequencyScroller?.drag(e)}onDecibelRangeChanged(e){let{min:t,max:i}=e.detail;t!==void 0&&(this.minDecibels=t,this.configProvider.update(s=>s.minDecibels=t)),i!==void 0&&(this.maxDecibels=i,this.configProvider.update(s=>s.maxDecibels=i))}onSpectrumHighlightChanged(e){e.detail.fraction!==void 0?this.setTunedFrequencyFraction(e.detail.fraction):e.detail.startFraction!==void 0?this.setSidebandFraction("left",e.detail.startFraction):e.detail.endFraction!==void 0&&this.setSidebandFraction("right",e.detail.endFraction)}setTunedFrequencyFraction(e){let t=this.frequency.center-this.bandwidth/2+this.frequency.leftBand,i=this.frequency.center+this.bandwidth/2-this.frequency.rightBand,s=Math.max(t,Math.min(this.frequency.center+this.bandwidth*(e-.5),i));s=this.tuningStep*Math.round(s/this.tuningStep),s<t&&(s+=this.tuningStep),s>i&&(s-=this.tuningStep),this.setTunedFrequency(s)}setSidebandFraction(e,t){let i=Math.floor(this.frequency.offset+this.bandwidth/2),s=Math.floor(this.bandwidth/2-this.frequency.offset),n=Math.floor(Math.abs(this.frequency.offset-this.bandwidth*(t-.5))),o=q(this.mode);switch(this.mode.scheme){case"WBFM":return;case"NBFM":case"AM":case"CW":o.setBandwidth(Math.min(n,i,s)*2);break;case"LSB":if(e=="right")return;o.setBandwidth(Math.min(n,i));break;case"USB":if(e=="left")return;o.setBandwidth(Math.min(n,s));break}this.setMode(o.mode)}onStereoStatusEvent(e){this.stereoStatus=e.detail}onRadioEvent(e){switch(e.detail.type){case"started":window.dispatchEvent(new CustomEvent("tallow-playing",{detail:{playing:!0}})),this.playing=!0;break;case"stopped":window.dispatchEvent(new CustomEvent("tallow-playing",{detail:{playing:!1}})),this.playing=!1;break;case"directSampling":this.gainDisabled=e.detail.active;break;case"error":let t=e.detail.exception;if(t.type===v.NoDeviceSelected&&t.cause.name==="NotFoundError")return;t.type==v.NoUsbSupport?alert("This browser does not support the HTML5 USB API. Please try Chrome, Edge, or Opera on a computer or Android."):this.errorState||(this.errorState=!0,this.stopWakelock(),t.cause?alert(`${t.message}

Caused by: ${t.cause}`):alert(t.message));break;default:}}};R([w(),C("design:type",Number)],M.prototype,"sampleRate",void 0);R([w(),C("design:type",Number)],M.prototype,"ppm",void 0);R([w(),C("design:type",Number)],M.prototype,"fftSize",void 0);R([w(),C("design:type",Boolean)],M.prototype,"biasTee",void 0);R([w(),C("design:type",Number)],M.prototype,"bandwidth",void 0);R([w(),C("design:type",Boolean)],M.prototype,"stereoStatus",void 0);R([w(),C("design:type",Number)],M.prototype,"minDecibels",void 0);R([w(),C("design:type",Number)],M.prototype,"maxDecibels",void 0);R([w(),C("design:type",Boolean)],M.prototype,"playing",void 0);R([w(),C("design:type",Boolean)],M.prototype,"errorState",void 0);R([w(),C("design:type",Boolean)],M.prototype,"needsReload",void 0);R([w(),C("design:type",Number)],M.prototype,"scale",void 0);R([w(),C("design:type",Object)],M.prototype,"frequency",void 0);R([w(),C("design:type",Number)],M.prototype,"tuningStep",void 0);R([w(),C("design:type",Object)],M.prototype,"mode",void 0);R([w(),C("design:type",Object)],M.prototype,"gain",void 0);R([w(),C("design:type",Boolean)],M.prototype,"gainDisabled",void 0);R([w(),C("design:type",Object)],M.prototype,"lowFrequencyMethod",void 0);R([w(),C("design:type",Number)],M.prototype,"fmDeemph",void 0);R([w(),C("design:type",Object)],M.prototype,"performanceTradeoff",void 0);R([w(),C("design:type",Object)],M.prototype,"windowState",void 0);R([w(),C("design:type",String)],M.prototype,"presetSortColumn",void 0);R([w(),C("design:type",Array)],M.prototype,"presets",void 0);R([y("#spectrum"),C("design:type",typeof(Tn=typeof L<"u"&&L)=="function"?Tn:Object)],M.prototype,"spectrumView",void 0);R([y("rr-main-controls"),C("design:type",typeof(An=typeof _<"u"&&_)=="function"?An:Object)],M.prototype,"mainControlsWindow",void 0);R([y("rr-settings"),C("design:type",typeof(kn=typeof G<"u"&&G)=="function"?kn:Object)],M.prototype,"settingsWindow",void 0);R([y("rr-presets"),C("design:type",typeof(Bn=typeof D<"u"&&D)=="function"?Bn:Object)],M.prototype,"presetsWindow",void 0);M=R([S("radioreceiver-main"),C("design:paramtypes",[])],M);var er=class{constructor(e,t,i,s){this.bandwidth=e,this.scale=t,this.setFrequency=s,this.original={...i}}drag(e){let i=-e.detail.fraction*this.bandwidth,s=this.original.center+i;s=this.scale*Math.round(s/this.scale);let n={...this.original,center:s,offset:this.original.center+this.original.offset-s};n.offset-n.leftBand<=-this.bandwidth/2&&(n.offset=n.leftBand-this.bandwidth/2),this.bandwidth/2<=n.offset+n.rightBand&&(n.offset=this.bandwidth/2-n.rightBand),this.scheduleFrequencyChange(n)}cancel(){this.newFreq=this.original,this.changeFrequency()}finish(){this.changeFrequency()}scheduleFrequencyChange(e){this.newFreq=e,this.timeout==null&&(this.timeout=window.setTimeout(()=>this.changeFrequency(),50))}changeFrequency(){this.newFreq!==void 0&&(this.setFrequency(this.newFreq),this.newFreq=void 0,clearTimeout(this.timeout),this.timeout=void 0)}};Yr();
/*! Bundled license information:

@lit/reactive-element/css-tag.js:
  (**
   * @license
   * Copyright 2019 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/reactive-element.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

lit-html/lit-html.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

lit-element/lit-element.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

lit-html/is-server.js:
  (**
   * @license
   * Copyright 2022 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/custom-element.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/property.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/state.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/event-options.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/base.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/query.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/query-all.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/query-async.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/query-assigned-elements.js:
  (**
   * @license
   * Copyright 2021 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)

@lit/reactive-element/decorators/query-assigned-nodes.js:
  (**
   * @license
   * Copyright 2017 Google LLC
   * SPDX-License-Identifier: BSD-3-Clause
   *)
*/
