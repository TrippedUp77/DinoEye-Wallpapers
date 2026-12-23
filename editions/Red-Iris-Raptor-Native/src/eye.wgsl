struct Params {
    time_gaze_open: vec4f,
    radius_wave_energy: vec4f,
    size: vec4f,
}
var<push_constant> frame: Params;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var iris: texture_2d<f32>;
@group(0) @binding(3) var filtering_sampler: sampler;

struct Pixel {
    @builtin(position) pos: vec4f,
    @location(0) code: vec2f,
    @location(1) uv: vec2f,
    @location(2) @interpolate(flat) tint: vec4f,
    @location(3) @interpolate(flat) fx: vec4f,
}

@vertex fn vs(@builtin(vertex_index) v: u32, @location(0) cell: vec2f,
              @location(1) rgb: vec3f, @location(2) track: vec3f, @location(3) threshold: f32) -> Pixel {
    var out: Pixel;
    let t = frame.time_gaze_open;
    let pulse = frame.radius_wave_energy;
    let corner = vec2f(f32(v & 1u), f32(v >> 1u));
    let size = frame.size.xy;
    let xy = floor((cell + corner)*size/vec2f(200,76)+0.5)/size;
    let visible = select(1.,0.,threshold > t.w);
    out.pos = vec4f((xy*2.-1.)*vec2f(1,-1)*visible,0.,1.);
    out.code = vec2f(xy.x + fract(track.x + track.y*t.x), (track.z + corner.y)/16.);
    out.uv = ((xy-0.5)*vec2f(200,125)-t.yz)/96.+0.5;
    out.tint = vec4f(rgb,select(0.,1.,threshold>=0.));
    out.fx = vec4f(0.);
    if threshold>=0. && visible>0. {
        let d = (cell+0.5)*vec2f(1.,125./76.)-vec2f(100.,62.5)-t.yz;
        if abs(d.x)>49. || abs(d.y)>49. {out.tint.a=0.;return out;}
        if pulse.z==0. && (abs(d.x)>17. || abs(d.y)>29.) {return out;}
        let slit = abs(d.x)-pulse.x*(1.-d.y*d.y/420.25);
        let outer = smoothstep(-0.68,0.68,slit);
        let rim = 1.-smoothstep(0.3,1.75,abs(slit-0.7));
        let ring = pulse.z*(1.-smoothstep(0.25,2.65,abs(length(d)-pulse.y)));
        let shine = max(ring,rim*0.74);
        let glint = 2.-smoothstep(1.7,4.35,length(d+vec2f(5.5,6.)))-smoothstep(0.9,2.15,length(d-vec2f(6.,2.)));
        let fire = mix(vec3f(255,18,57)/255.,vec3f(1.),ring*0.64);
        out.fx = vec4f(mix(fire*outer*shine,vec3f(0.93,0.97,1.),glint),1.-outer*(1.-shine)*(1.-glint));
        if out.fx.a==1. {out.tint.a=0.;}
    }
    return out;
}
@fragment fn fs(p: Pixel) -> @location(0) vec4f {
    var color = p.tint.rgb;
    if p.tint.a>0. && all(abs(p.uv-0.5)<vec2f(0.5)) {
        let overlay = textureSampleLevel(iris,filtering_sampler,p.uv,0.);
        color = overlay.rgb+(1.-overlay.a)*color;
    }
    return vec4f((color*(1.-p.fx.a)+p.fx.rgb)*(1.-textureSampleLevel(atlas,filtering_sampler,p.code,0.).r),1.);
}

