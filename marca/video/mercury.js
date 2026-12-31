// The website's quicksilver (site/mercury.js), drawn from given blobs instead of a simulation, so every render gives the same frames.
const MAX=20,FRAG=`#version 300 es
precision highp float;
uniform vec2 uRes;uniform float uT,uK,uWob,uAng;uniform int uN,uFrom;uniform vec4 uB[${MAX}];uniform vec3 uRing,uCast;uniform float uCell;uniform sampler2D uAtlas,uWall;out vec4 frag;
float field(vec2 q,out vec2 dir,out float rad,out float w[${MAX}]){float dist[${MAX}];vec2 to[${MAX}];float best=1e9;
 for(int i=0;i<uN;i++){vec2 v=q-uB[i].xy;float l=length(v)+1e-4,r=uB[i].z;
  if(uB[i].w<0.){float a=atan(v.y,v.x),far=smoothstep(.15,.95,l/r);r*=1.+far*(uWob*cos(2.*(a-uAng))+.006*sin(3.*a+uT*3.)+.004*sin(5.*a-uT*5.));}
  dist[i]=l-r;to[i]=v/l;best=min(best,dist[i]);}
 float sum=0.;dir=vec2(0.);rad=0.;for(int i=0;i<uN;i++){w[i]=exp(-(dist[i]-best)/uK);sum+=w[i];}
 for(int i=0;i<uN;i++){w[i]/=sum;dir+=to[i]*w[i];rad+=uB[i].z*w[i];}return best-uK*log(sum);}
vec3 photo(int k,vec2 uv,float px){uv=clamp(uv,.02,.98);vec2 cell=vec2(float(k%5),float(k/5));return textureLod(uAtlas,(cell+uv)/vec2(5.,4.),clamp(log2(640./px),0.,4.)).rgb;}
void main(){vec2 q=vec2(gl_FragCoord.x,uRes.y-gl_FragCoord.y);float w[${MAX}];vec2 dir;float rad;float d=field(q,dir,rad,w);
 float ws[${MAX}];vec2 ds;float rs;float s=field(q-vec2(rad*.03,rad*.07),ds,rs,ws);
 float shade=.42*exp(-max(s,0.)/(rs*.07+2.))+.3*exp(-max(s,0.)/(rs*.3+2.));vec4 table=vec4(uCast*shade,shade);
 float a=smoothstep(.8,-.8,d);if(a<=0.){frag=table;return;}
 float t=clamp(-d/(rad*.98),0.,1.),edge=1.-t;vec2 n=dir*edge;
 if(uRing.z<2.2){vec2 v=q-uRing.xy;float l=length(v)+.001,front=uRing.z*620.;n+=v/l*sin((l-front)*.05)*exp(-pow((l-front)/85.,2.))*.17*exp(-uRing.z*1.5);}
 n+=.012*vec2(sin(q.y*.021+uT*3.),cos(q.x*.019-uT*3.));
 float m=min(length(n),.995);n*=m/max(length(n),1e-4);float z=sqrt(1.-m*m);vec2 p=n/(.42+z);
 vec3 seen=vec3(0.);
 for(int i=0;i<uN;i++)if(w[i]>.004){if(uB[i].w<0.)seen+=w[i]*textureLod(uWall,p*.56+.5,clamp(log2(1024./max(uB[i].z,1.))+m*m*1.4,0.,5.)).rgb;else seen+=w[i]*photo(int(uB[i].w),p*vec2(.62,.8)+.5,uB[i].z*2.);}
 float grey=dot(seen,vec3(.3,.59,.11));vec3 c=mix(vec3(grey),seen,.9);c=mix(c,c*c*(3.-2.*c),.5)*vec3(.94,.97,1.02);
 float up=.5-.5*dir.y,side=.5+.5*dir.x;vec3 sky=mix(vec3(.50,.54,.60),vec3(.97,.98,1.),smoothstep(.15,.95,up*.8+(1.-side)*.3));sky*=.86+.14*sin(6.*dir.x+3.*dir.y+uT);
 c=mix(c,sky,smoothstep(.78,.89,m)*.95);c=mix(c,vec3(.05,.055,.07),smoothstep(.90,.93,m)*.88);
 vec3 orange=mix(vec3(.62,.24,.07),vec3(1.,.74,.52),up);c=mix(c,orange,smoothstep(.945,.97,m));c=mix(c,vec3(.16,.06,.03),smoothstep(.98,1.,m)*.7);
 vec2 g=mat2(.94,-.34,.34,.94)*p;vec2 b=abs(g-vec2(-.30,-.60))-vec2(.27,.055+.05*(g.x+.3));float win=smoothstep(.035,-.02,max(b.x,b.y));
 vec2 b2=abs(g-vec2(.42,.66))-vec2(.20,.016);win+=.55*smoothstep(.03,-.01,max(b2.x,b2.y));c+=win*.75*(1.-smoothstep(.8,.9,m));
 frag=vec4(mix(table.rgb,c,a),mix(table.a,1.,a));}`;
/** blobs: [x, y, radius, photo or -1 for the wall of `hung` photos] */
async function mercury(W,H){
  const atlas=new Image;atlas.src=ATLAS;await atlas.decode();
  const cv=Object.assign(document.createElement('canvas'),{width:W,height:H}),gl=cv.getContext('webgl2',{premultipliedAlpha:true,antialias:false,preserveDrawingBuffer:true}),P=gl.createProgram();
  for(const[k,s]of[[gl.VERTEX_SHADER,'#version 300 es\nin vec2 p;void main(){gl_Position=vec4(p,0.,1.);}'],[gl.FRAGMENT_SHADER,FRAG]]){const o=gl.createShader(k);gl.shaderSource(o,s);gl.compileShader(o);if(!gl.getShaderParameter(o,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(o));gl.attachShader(P,o)}
  gl.linkProgram(P);gl.useProgram(P);gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());gl.bufferData(gl.ARRAY_BUFFER,new Float32Array([-1,-1,3,-1,-1,3]),gl.STATIC_DRAW);const loc=gl.getAttribLocation(P,'p');gl.enableVertexAttribArray(loc);gl.vertexAttribPointer(loc,2,gl.FLOAT,false,0,0);
  const at=n=>gl.getUniformLocation(P,n),tex=(u,img)=>{gl.activeTexture(gl.TEXTURE0+u);if(!tex[u]){gl.bindTexture(gl.TEXTURE_2D,tex[u]=gl.createTexture());gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR)}gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,img);gl.generateMipmap(gl.TEXTURE_2D)};
  tex(0,atlas);const wall=Object.assign(document.createElement('canvas'),{width:2048,height:2048}),w=wall.getContext('2d');let had='';
  const hang=L=>{const key=L.join();if(key===had)return;had=key;const rows=Math.max(1,Math.round(Math.sqrt(L.length)*.92)),h=2048/rows;let k=0;w.fillStyle='#101114';w.fillRect(0,0,2048,2048);
    for(let r=0;r<rows;r++){const n=Math.floor(L.length*(r+1)/rows)-Math.floor(L.length*r/rows),W=2048/n;for(let c=0;c<n;c++,k++){const s=Math.max(W/640,h/480),sw=W/s,sh=h/s,i=L[k];w.drawImage(atlas,i%5*640+(640-sw)/2,Math.floor(i/5)*480+(480-sh)/2,sw,sh,c*W+7,r*h+7,W-14,h-14)}}tex(1,wall)};
  gl.uniform1i(at('uAtlas'),0);gl.uniform1i(at('uWall'),1);gl.uniform2f(at('uRes'),W,H);const D=new Float32Array(MAX*4);
  return{cv,atlas,draw({blobs,hung=[0],K=34,T=0,wob=0,ang=0,ring=[0,0,9],cast=[.34,.09,0]}){hang(hung);const B=blobs.filter(b=>b[2]>.5).slice(0,MAX);D.fill(0);B.forEach((b,i)=>D.set(b,i*4));
    gl.uniform4fv(at('uB'),D);gl.uniform1i(at('uN'),B.length);gl.uniform1f(at('uK'),K);gl.uniform1f(at('uT'),T);gl.uniform1f(at('uWob'),wob);gl.uniform1f(at('uAng'),ang);gl.uniform3f(at('uRing'),...ring);gl.uniform3f(at('uCast'),...cast);
    gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT);if(B.length)gl.drawArrays(gl.TRIANGLES,0,3);gl.finish();return cv}}}
