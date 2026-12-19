@group(1) @binding(0) var landscape: texture_2d<f32>;
@group(1) @binding(1) var linear_filter: sampler;
@group(1) @binding(2) var engraving: texture_2d<f32>;


fn display(c:vec3f) -> vec3f {
    let v = clamp(c,vec3f(0.0),vec3f(1.0));
    if frame.style.y<0.5 { return v; }
    return select(pow((v+0.055)/1.055,vec3f(2.4)),v/12.92,v<=vec3f(0.04045));
}

@fragment
fn finish(in: ScreenPoint) -> @location(0) vec4f {
    var c = textureSample(landscape,linear_filter,in.uv).rgb;
    let edge = in.uv-0.5;
    let dust = hash(floor(in.pos.xy))-0.5;
    let offset = (in.pos.xy-frame.button.xy)/frame.button.z;
    let penumbra = gaussian(length(offset-vec2f(0.025,0.12))*1.18);
    c *= 1.04-0.27*dot(edge,edge)-0.58*penumbra;
    c += dust*0.017;
    return vec4f(display(c),1.0);
}

struct MetalPoint {
    @builtin(position) pos: vec4f,
    @location(0) local: vec2f,
    @location(1) normal: vec3f,
    @location(2) radius: f32,
}

@vertex
fn dome(@builtin(vertex_index) v:u32) -> MetalPoint {
    // Radial mesh of a flattened hemisphere. The outer rings are denser to
    // resolve the steep metal lip. Coordinates here use Y down, like the mouse.
    let cell = v/6u;
    let grid = vec2f(f32(cell%128u),f32(cell/128u))+QUAD[v%6u];
    let theta = TAU*grid.x/128.0;
    let phi = 0.25*TAU*grid.y/40.0;
    let dir = vec2f(cos(theta),sin(theta));
    let r = sin(phi);
    let age = frame.button.w;
    let crest = r-2.0*age;
    let amplitude = 0.029*exp(-3.1*age)*gaussian(2.5*crest);
    let ripple = amplitude*sin(21.0*crest);
    let slope = amplitude*(21.0*cos(21.0*crest)-12.5*crest*sin(21.0*crest));
    let flow = sin(3.0*theta+time()*1.34)+0.62*sin(5.0*theta-time()*0.94);
    let local = dir*r*(1.0+0.013*flow*r*r+ripple*0.6);
    let depth = 0.54*cos(phi)+ripple;
    let screen = (frame.button.xy+local*frame.button.z)/frame.screen.xy;
    let pos = vec4f(screen.x*2.0-1.0,1.0-screen.y*2.0,0.5-0.4*depth,1.0);
    let radial = 0.54*r - slope*cos(phi)*smoothstep(0.0,0.15,r);
    let normal = normalize(vec3f(dir*radial+0.023*r*r*flow*dir.yx,cos(phi)));
    return MetalPoint(pos,local,normal,r);
}

fn logo_mask(p:vec2f) -> f32 {
    let uv = p/1.12+0.5;
    let dx = 0.32/(1.12*frame.button.z);
    let a = textureSample(engraving,linear_filter,uv+vec2f(dx,dx)).r;
    let b = textureSample(engraving,linear_filter,uv+vec2f(-dx,dx)).r;
    let c = textureSample(engraving,linear_filter,uv+vec2f(dx,-dx)).r;
    let d = textureSample(engraving,linear_filter,uv-vec2f(dx,dx)).r;
    let inside = all(uv>=vec2f(0.0)) && all(uv<=vec2f(1.0));
    return select(0.0,(a+b+c+d)*0.25,inside);
}

@fragment
fn silver(in:MetalPoint) -> @location(0) vec4f {
    let n = normalize(in.normal);
    let p = in.local;
    let r = in.radius;
    let ray = reflect(vec3f(0.0,0.0,-1.0),n);
    let fresnel = pow(1.0-max(0.0,n.z),3.0);
    // Convex screen-space reflection, sampled before the button is drawn.
    let uv = vec2f(0.5,0.433)+ray.xy*vec2f(-0.49,0.54);
    let scenery = textureSample(landscape,linear_filter,uv).rgb;
    let luminance = dot(scenery,vec3f(0.21,0.69,0.10));
    let silver_tint = vec3f(0.91,0.965,1.0);
    let surface = mix(vec3f(luminance)*silver_tint,scenery,0.54);
    let light = normalize(vec3f(-0.51,-0.79,0.53));
    let key = max(0.0,dot(n,light));
    let sky = 1.0-smoothstep(-0.22,0.12,ray.y);
    let chrome = 0.63+0.3*sky-0.31*gaussian((ray.y-0.105)*6.0)+0.10*ray.y;
    var c = mix(chrome*silver_tint,surface,0.23+0.51*smoothstep(0.21,0.83,r));
    c *= 0.94+0.14*sky-0.33*smoothstep(0.68,0.90,r);
    c += 0.35*pow(key,14.0)+0.67*pow(key,115.0);
    // An inner dark return and two bright lines along the rolled edge.
    c *= 1.0-0.63*gaussian((r-0.917)*45.0);
    let facing = dot(normalize(p+0.00001),light.xy);
    c += silver_tint*(0.62+0.34*facing)*gaussian((r-0.959)*55.0);
    c += (0.53+frame.style.x*0.38)*fresnel;
    let sweep = -0.61+0.06*sin(time()*1.17);
    let flash = (p.y-sweep-0.4*p.x*p.x-0.39*p.x);
    c += vec3f(1.0,0.98,0.91)*gaussian(flash*23.0)*gaussian((p.x+0.37)*3.1)*0.53;
    c += vec3f(0.82,0.98,1.0)*gaussian((r-0.80)*28.0)*max(-facing,0.0)*0.35;
    c += 0.06*frame.style.x;
    let mark = logo_mask(p);
    let raised = logo_mask(p-vec2f(0.005,0.024));
    let cut = logo_mask(p+vec2f(0.004,0.018));
    let ink = mix(vec3f(0.052,0.165,0.14),vec3f(0.026,0.087,0.174),night());
    c = mix(c,vec3f(1.0),raised*0.88);
    c = mix(c,ink+0.078*(p.y+0.42)-0.05*(1.0-cut),mark);
    let alpha = clamp((1.0-r)*frame.button.z+0.06,0.0,1.0);
    return vec4f(display(c),alpha);
}
