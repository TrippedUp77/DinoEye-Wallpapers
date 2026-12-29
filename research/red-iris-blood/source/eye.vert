#version 410 core
layout(location=0) in vec2 cell;
layout(location=1) in vec3 rgb;
layout(location=2) in vec3 track;
layout(location=3) in float threshold;
uniform vec4 state;
uniform vec4 pulse;
uniform vec2 size;
out vec2 code;
out vec2 uv;
flat out vec4 tint;
flat out vec4 fx;
void main(){
    vec2 corner=vec2(gl_VertexID&1,gl_VertexID>>1);
    vec2 xy=floor((cell+corner)*size/vec2(200,76)+.5)/size;
    float visible=threshold>state.w?0.:1.;
    gl_Position=vec4((xy*2.-1.)*vec2(1,-1)*visible,0.,1.);
    float phase=track.x;
    if(pulse.w>0.) phase=float(fract(double(phase)+double(track.y)*256.0lf*double(pulse.w)));
    code=vec2(xy.x+fract(phase+track.y*state.x),(track.z+corner.y)/16.);
    uv=((xy-.5)*vec2(200,125)-state.yz)/96.+.5;
    tint=vec4(rgb,threshold>=0.?1.:0.);
    fx=vec4(0.);
    if(threshold<0.||visible==0.)return;
    vec2 d=(cell+.5)*vec2(1.,125./76.)-vec2(100.,62.5)-state.yz;
    if(abs(d.x)>49.||abs(d.y)>49.){tint.a=0.;return;}
    if(pulse.z==0.&&(abs(d.x)>17.||abs(d.y)>29.))return;
    float slit=abs(d.x)-pulse.x*(1.-d.y*d.y/420.25);
    float outer=smoothstep(-.68,.68,slit);
    float rim=1.-smoothstep(.3,1.75,abs(slit-.7));
    float ring=pulse.z*(1.-smoothstep(.25,2.65,abs(length(d)-pulse.y)));
    float shine=max(ring,rim*.74);
    float glint=2.-smoothstep(1.7,4.35,length(d+vec2(5.5,6.)))-smoothstep(.9,2.15,length(d-vec2(6.,2.)));
    vec3 fire=mix(vec3(255,18,57)/255.,vec3(1.),ring*.64);
    fx=vec4(mix(fire*outer*shine,vec3(.93,.97,1.),glint),1.-outer*(1.-shine)*(1.-glint));
    if(fx.a==1.)tint.a=0.;
}
