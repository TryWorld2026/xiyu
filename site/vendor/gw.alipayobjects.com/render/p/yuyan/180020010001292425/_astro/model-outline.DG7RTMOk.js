const n=1.5;function a(e,t,o,i){const r=Math.max(1,Math.min(t,o*i));e.set(r,Math.max(1,r/i))}function l(e,t,o,i="#222522"){return t(new e.ShaderMaterial({side:e.BackSide,depthWrite:!1,uniforms:{width:{value:1.5},viewport:{value:o},ink:{value:new e.Color(i)}},vertexShader:`uniform float width; uniform vec2 viewport;
   void main(){
    vec4 p=projectionMatrix*modelViewMatrix*vec4(position,1.);
    vec2 projected=(projectionMatrix*vec4(normalize(normalMatrix*normal),0.)).xy;
    vec2 pixelDirection=projected*viewport;
    float lengthPx=length(pixelDirection);
    if(lengthPx>0.0001)p.xy+=pixelDirection/lengthPx*2.*width/viewport*p.w;
    gl_Position=p;
   }`,fragmentShader:"uniform vec3 ink; void main(){gl_FragColor=vec4(ink,1.);}"}))}export{n as M,l as c,a as s};
