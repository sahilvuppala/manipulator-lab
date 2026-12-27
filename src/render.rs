//! Browser GPU adapter. Geometry and interaction are computed in Rust.
use crate::scene::Scene;
use glam::{Mat4, Vec3 as P};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlProgram};
const VERT: &str = r#"#version 300 es
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
layout(location=2) in vec3 color;
uniform mat4 matrix;
out vec3 p,n,tint;
void main(){
 gl_Position=matrix*vec4(position,1.);
 p=position; n=normal; tint=color;
}"#;
const FRAG: &str = r#"#version 300 es
precision highp float;
in vec3 p,n,tint;
uniform vec3 eye;
out vec4 pixel;
float line(vec2 v){
 vec2 g=abs(fract(v-.5)-.5)/max(fwidth(v),vec2(.0001));
 return 1.-min(min(g.x,g.y),1.);
}
void main(){
 if(tint.r< -1.5){
    float dots=1.-smoothstep(.08,.16,length(fract(p.xy*19.)-.5));
    pixel=vec4(.17,.58,1.,.115+.28*dots);return;
 }
 if(tint.r<0.){
    vec2 u=p.xz;
    float grid=.32*line(u*5.)+.23*line(u);
    float fade=exp(-.075*dot(u,u));
    float shade=exp(-12.*dot(u,u));
    pixel=vec4(mix(vec3(.25,.37,.54),vec3(.009,.018,.03),shade),mix(grid*fade,.97,shade));
    return;
 }
 vec3 N=normalize(n);
 vec3 L=normalize(vec3(-.38,.82,.56));
 vec3 V=normalize(eye);
 float lambert=max(0.,dot(N,L));
 float top=max(0.,N.y);
 float rim=pow(1.-abs(dot(N,V)),3.);
 float glint=pow(max(0.,dot(N,normalize(L+V))),48.);
 float fill=max(0.,dot(N,normalize(vec3(.8,.45,-.6))));
 vec3 c=tint*(vec3(.45,.50,.59)+.54*lambert+.16*top+.29*fill);
 c+=vec3(.77,.88,1.)*(glint*.45+rim*.2);
 pixel=vec4(c,1.);
}"#;
pub struct Render {
    gl: Gl,
    canvas: HtmlCanvasElement,
    program: WebGlProgram,
}
impl Render {
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, JsValue> {
        let gl: Gl = canvas
            .get_context("webgl2")?
            .ok_or("WebGL 2 is disabled or unsupported.")?
            .dyn_into()?;
        let program = gl.create_program().ok_or("Graphics program unavailable")?;
        for (kind, src) in [(Gl::VERTEX_SHADER, VERT), (Gl::FRAGMENT_SHADER, FRAG)] {
            let s = gl.create_shader(kind).ok_or("No shader support")?;
            gl.shader_source(&s, src);
            gl.compile_shader(&s);
            if gl.get_shader_parameter(&s, Gl::COMPILE_STATUS).as_bool() != Some(true) {
                return Err(gl.get_shader_info_log(&s).unwrap_or_default().into());
            }
            gl.attach_shader(&program, &s);
            gl.delete_shader(Some(&s));
        }
        gl.link_program(&program);
        if gl
            .get_program_parameter(&program, Gl::LINK_STATUS)
            .as_bool()
            != Some(true)
        {
            return Err("Could not link graphics program".into());
        }
        gl.use_program(Some(&program));
        let buffer = gl.create_buffer().ok_or("GPU buffer unavailable")?;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
        for i in 0..3 {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_pointer_with_i32(i, 3, Gl::FLOAT, false, 36, 12 * i as i32)
        }
        gl.enable(Gl::DEPTH_TEST);
        gl.enable(Gl::BLEND);
        gl.blend_func_separate(
            Gl::SRC_ALPHA,
            Gl::ONE_MINUS_SRC_ALPHA,
            Gl::ONE,
            Gl::ONE_MINUS_SRC_ALPHA,
        );
        Ok(Self {
            gl,
            canvas,
            program,
        })
    }
    pub fn paint(&self, s: &Scene, m: Mat4, eye: P, w: f32, h: f32) {
        let gl = &self.gl;
        let ratio = web_sys::window().unwrap().device_pixel_ratio().min(2.) as f32;
        let (w, h) = ((w * ratio) as u32, (h * ratio) as u32);
        if self.canvas.width() != w || self.canvas.height() != h {
            self.canvas.set_width(w);
            self.canvas.set_height(h)
        }
        gl.viewport(0, 0, w as i32, h as i32);
        gl.clear_color(0., 0., 0., 0.);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        gl.uniform_matrix4fv_with_f32_array(
            gl.get_uniform_location(&self.program, "matrix").as_ref(),
            false,
            &m.to_cols_array(),
        );
        gl.uniform3f(
            gl.get_uniform_location(&self.program, "eye").as_ref(),
            eye.x,
            eye.y,
            eye.z,
        );
        let verts = js_sys::Float32Array::from(s.data.as_slice());
        gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &verts, Gl::DYNAMIC_DRAW);
        gl.draw_arrays(Gl::TRIANGLES, 0, (s.data.len() / 9) as i32);
    }
}
