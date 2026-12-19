// Soft-edged banks of sunlit cumulus. The cloud silhouette is the union of
// overlapping lobes, disturbed at three scales for a dry brush edge.
fn puff(p:vec2f, center:vec2f, r:vec2f) -> f32 {
    return (1.0-length((p-center)/r))*r.y;
}

fn cloud_mass(p:vec2f) -> f32 {
    var d = puff(p,vec2f(0.0,0.005),vec2f(0.42,0.051));
    d = max(d,puff(p,vec2f(-0.15,0.048),vec2f(0.14,0.079)));
    d = max(d,puff(p,vec2f(-0.08,0.105),vec2f(0.095,0.081)));
    d = max(d,puff(p,vec2f(0.0,0.132),vec2f(0.103,0.103)));
    d = max(d,puff(p,vec2f(0.087,0.10),vec2f(0.076,0.092)));
    d = max(d,puff(p,vec2f(0.152,0.065),vec2f(0.085,0.070)));
    d = max(d,puff(p,vec2f(0.236,0.03),vec2f(0.069,0.051)));
    d = max(d,puff(p,vec2f(-0.267,0.025),vec2f(0.054,0.046)));
    return d;
}

fn cumulus(base:vec3f, p:vec2f, distance_fade:f32, seed:f32) -> vec3f {
    if abs(p.x)>0.49 || p.y< -0.086 || p.y>0.28 { return base; }
    let field = p*27.0 + vec2f(15.7,32.6)*seed;
    let coarse = noise(field);
    let mid = noise(field*2.7 + 7.0);
    let detail = noise(field*7.3);
    let warp = 0.037*(coarse-0.5) + 0.017*(mid-0.5) + 0.008*(detail-0.5);
    let d = cloud_mass(p)+warp;
    let density = smoothstep(-0.004,0.004,d);
    let shade = cloud_mass(p+vec2f(-0.038,0.047))+warp;
    let white = smoothstep(-0.018,0.012,-shade+0.12*(p.y-0.06));
    let broken = smoothstep(0.48,0.57,0.45*coarse+0.22*mid+0.33*noise(field*0.52-9.0));
    let bright = max(white,broken*0.39)*smoothstep(-0.06,0.06,p.y+warp*2.0);
    let edge = (1.0-smoothstep(0.0,0.014,d))*smoothstep(-0.012,0.12,p.y);
    let day = mix(vec3f(0.69,0.83,0.92),vec3f(1.0,1.0,0.965),bright)+0.085*edge;
    let dark = mix(vec3f(0.035,0.080,0.184),vec3f(0.135,0.24,0.385),bright)+vec3f(0.16,0.21,0.27)*edge;
    return mix(base,mix(day,dark,night()),density*(1.0-distance_fade));
}

fn stars(uv:vec2f, scale:f32) -> f32 {
    let p = uv*scale;
    let cell = floor(p);
    let v = hash(cell);
    let loc = vec2f(hash(cell+19.0),hash(cell+42.0))*0.78+0.11;
    let r = length(fract(p)-loc);
    let intensity = 0.8+0.2*sin(143.0*v+time()*(v+0.3));
    return smoothstep(0.64,1.0,v)*intensity*(gaussian(18.0*r)+0.17*gaussian(5.2*r));
}

@fragment
fn sky_color(in:ScreenPoint) -> @location(0) vec4f {
    let p = vec2f((in.uv.x-0.5)*aspect(), HORIZON-in.uv.y)/focal();
    let altitude = smoothstep(0.0,0.62,p.y);
    let day = mix(vec3f(0.87,0.967,0.913),vec3f(0.105,0.53,0.86),sqrt(altitude))
        + vec3f(-0.065,0.058,0.037)*sin(altitude*3.1);
    var dark = mix(vec3f(0.24,0.43,0.57),vec3f(0.018,0.033,0.138),pow(altitude,0.38));
    dark += vec3f(0.77,0.89,1.0)*(stars(p,24.0)+0.72*stars(p,47.0))*smoothstep(0.07,0.25,p.y);
    let light = p-vec2f(-min(0.30,aspect()*0.265),0.325);
    let r = length(light);
    let lunar = noise(light*113.0)*noise(light*61.0);
    let radius = mix(0.032,0.046,night());
    let disc = 1.0-smoothstep(radius-0.001,radius+0.001,r);
    let moon = disc*(1.0-0.22*lunar);
    dark += vec3f(0.30,0.55,0.90)*(0.44*gaussian(r*9.0)+0.34*gaussian(r*19.0));
    dark = mix(dark,vec3f(0.97,1.0,1.0),moon);
    var sky = mix(day,dark,night());
    let cirrus = noise(vec2f(p.x*7.0-time()*0.034,p.y*63.0)+noise(p*15.0)*1.5);
    sky += (1.0-night()*0.8)*vec3f(0.19,0.13,0.07)*smoothstep(0.64,0.98,cirrus);
    let drift = time()*0.007;
    let low_x = (p.x-drift*0.6+0.31)/0.67;
    let low = vec2f(fract(low_x)-0.5,(p.y-0.104)*2.65);
    sky = cumulus(sky,low,0.32,floor(low_x)+5.0);
    // Alternate windward and leeward silhouettes. Keep the edges of each cell
    // transparent so a bank can cross the whole sky without jumping.
    let bx = (p.x-drift-0.03)/1.23;
    let cell = floor(bx);
    let variant = fract(cell*0.5)*2.0;
    let u = (fract(bx)-0.5)*mix(-1.04,1.0,variant);
    let v = (p.y-mix(0.173,0.155,variant))*mix(1.36,0.88,variant);
    let bank = vec2f(u,v+0.031*(1.0-variant)*sin(31.0*u+1.6));
    sky = cumulus(sky,bank,0.035,cell+1.0);
    let wisps = noise(vec2f(p.x*3.2-drift*4.0, p.y*40.0));
    sky += (1.0-0.91*night())*vec3f(0.19,0.14,0.09)
        * smoothstep(0.52,0.93,wisps)*smoothstep(0.26,0.45,p.y);
    let sun = 0.37*gaussian(r*3.6)+0.31*gaussian(r*11.0)+0.63*disc;
    sky += (1.0-night())*vec3f(1.0,0.81,0.43)*sun;
    return vec4f(sky,1.0);
}
