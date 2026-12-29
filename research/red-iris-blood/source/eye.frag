#version 410 core
uniform sampler2D atlas;
uniform sampler2D iris;
in vec2 code;
in vec2 uv;
flat in vec4 tint;
flat in vec4 fx;
out vec4 result;
void main(){
    vec3 color=tint.rgb;
    if(tint.a>0. && all(lessThan(abs(uv-.5),vec2(.5)))){
        vec4 overlay=textureLod(iris,uv,0.);
        color=overlay.rgb+(1.-overlay.a)*color;
    }
    result=vec4((color*(1.-fx.a)+fx.rgb)*(1.-textureLod(atlas,code,0.).r),1.);
}
