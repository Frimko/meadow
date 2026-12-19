struct Painted {
    @builtin(position) pos: vec4f,
    @location(0) color: vec3f,
}

fn wind(p:vec2f) -> vec2f {
    let a = p.x*1.72 + p.y*0.94 - time()*2.2;
    let b = p.y*2.7 - p.x*0.5 - time()*1.23;
    let gust = sin(a+sin(b)*0.63);
    return vec2f(0.17+0.15*gust+0.062*sin(b+0.6*a),0.065*cos(a-b)+0.037*sin(b));
}

fn flex(p:vec3f, dir:vec2f, amount:f32) -> vec3f {
    return p + vec3f(dir.x,-0.46*dot(dir,dir),dir.y)*amount;
}

fn cloud_shadow(xz:vec2f) -> f32 {
    let a = xz.y*0.89+xz.x*0.51-0.21*time();
    let b = xz.x*0.25-xz.y*0.24-0.14*time();
    let shade = 0.62*sin(a+1.6*sin(b))+0.36*sin(3.21*b);
    return 0.71+0.29*smoothstep(-0.49,0.07,shade);
}

fn moonlight(c:vec3f,wet:f32) -> vec3f {
    let luma = dot(c,vec3f(0.21,0.68,0.11));
    let dark = c*vec3f(0.07,0.18,0.29)+luma*vec3f(0.06,0.12,0.31)+vec3f(0.009,0.021,0.066);
    return mix(c,dark + wet*vec3f(0.21,0.35,0.45),night());
}

fn haze(c:vec3f, z:f32) -> vec3f {
    let fog = mix(vec3f(0.74,0.87,0.73),vec3f(0.165,0.32,0.43),night());
    return mix(c,fog,0.41*smoothstep(5.5,35.0,z));
}

@vertex
fn terrain(@location(0) p:vec3f, @location(1) tint:vec3f, @location(2) info:vec2f) -> Painted {
    let moved = flex(p,wind(p.xz),info.x);
    var c = tint;
    if info.y==1.0 {
        c = mix(c,vec3f(0.48,0.70,0.25),smoothstep(5.0,26.0,p.z))*cloud_shadow(p.xz);
    }
    if info.x>0.0 {
        c *= 0.47+0.53*cloud_shadow(p.xz);
    }
    let rim = smoothstep(0.75,1.08,c.x)*max(0.0,info.x)*0.56;
    c = moonlight(c,rim);
    if p.z<36.0 {c = haze(c,p.z);}
    return Painted(project(moved),c);
}

@vertex
fn blade(@builtin(vertex_index) vertex:u32,@location(0) base:vec4f,@location(1) shape:vec4f) -> Painted {
    let t = f32(vertex/2u)*0.25;
    let side = f32(vertex%2u)*2.0-1.0;
    let h = base.w;
    let root = base.xyz;
    let breeze = wind(root.xz);
    let wave = breeze.x+0.05*sin(time()*3.4+shape.w*27.0);
    let bend = shape.y + wave;
    let width = shape.x*(1.0-t*t*0.98);
    let slope = shape.w-0.5;
    let x = h*bend*t*t+side*width;
    let y = h*(t-0.40*bend*bend*t*t*t)-side*width*bend*t;
    let z = (slope*0.7+breeze.y)*h*t*t+side*width*slope*1.3;
    let p = root+vec3f(x,y,z);

    let warm = clamp(shape.z*0.67+0.27*wave+0.14*sin(root.z*1.5+root.x),0.0,1.0);
    let tip = mix(vec3f(0.32,0.71,0.24),vec3f(0.91,0.94,0.25),warm);
    let mid = mix(vec3f(0.055,0.43,0.22),vec3f(0.50,0.75,0.13),warm);
    var grass = mix(vec3f(0.026,0.19,0.132),mid,smoothstep(0.0,0.7,t));
    grass = mix(grass,tip,t*t*t);
    let sunlit = cloud_shadow(root.xz);
    let lit_edge = 0.09*side*slope + 0.05*t*side;
    let glint = smoothstep(0.20,0.37,wave)*t*t*shape.z;
    grass = grass*(sunlit+lit_edge+0.13*slope)+vec3f(0.23,0.19,0.06)*glint;
    grass += vec3f(0.0,0.025,0.074)*(1.0-sunlit)*2.7;
    grass = moonlight(grass,glint*0.73+0.12*t*t*shape.w);
    return Painted(project(p),haze(grass,p.z));
}

@fragment
fn paint(in:Painted) -> @location(0) vec4f {
    return vec4f(in.color,1.0);
}

struct Mote {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) flicker: f32,
}

const QUAD = array<vec2f,6>(vec2f(0,0),vec2f(1,0),vec2f(1,1),vec2f(1,1),vec2f(0,1),vec2f(0,0));
@vertex
fn pollen(@builtin(vertex_index) v:u32,@builtin(instance_index) index:u32) -> Mote {
    let id = vec2f(f32(index),52.3);
    let t = time();
    let seed = hash(id);
    let z = 1.4+hash(id+1.0)*9.1;
    let x = (fract(seed+t*0.004)-0.5)*z*3.1 + 0.32*sin(t*0.7+seed*79.0);
    let y = 0.53+hash(id+2.0)*1.41 + 0.26*cos(t*0.82+seed*51.0);
    let uv = QUAD[v]*2.0-1.0;
    let radius = mix(0.017,0.080,night())+z*0.003;
    let pos = project(vec3f(vec2f(x,y)+uv*radius,z));
    let shimmer = 0.5+0.5*sin(seed*58.0+t*(1.1+seed));
    return Mote(pos,uv,shimmer*shimmer);
}

@fragment
fn glow(in:Mote) -> @location(0) vec4f {
    let r = length(in.uv);
    let day = (1.0-smoothstep(0.0,0.32,r))*0.85;
    let firefly = (1.0-smoothstep(0.06,0.15,r))+0.50*gaussian(2.6*r)+0.25*gaussian(5.0*r);
    let alpha = mix(day,firefly,night())*(0.14+0.86*in.flicker);
    let hue = mix(vec3f(1.0,1.0,0.81),vec3f(0.79,1.0,0.22),night()*smoothstep(0.04,0.22,r));
    return vec4f(hue,min(1.0,alpha));
}
