use crate::chunk::Mesh;
use crate::chunk::MeshVertex;
use crate::textures::{TEXTURE_COUNT, WATER};
use crate::{
    chunk::SIDE,
    world::{Key, RADIUS, World},
};
use std::{collections::BTreeMap, ptr};

const VERTEX: &str = r#"#version 330 core

layout(location=0) in vec3 position;
layout(location=1) in vec2 uv;
layout(location=2) in vec3 normal;

uniform mat4 mvp;
uniform vec2 origin;

out vec2 texCoord;
out vec3 worldPosition;
flat out vec3 faceNormal;

void main(){
    texCoord = uv;
    worldPosition = position + vec3(origin.x, 0.0, origin.y);
    faceNormal = normal;
    gl_Position = mvp * vec4(worldPosition, 1.0);
}
"#;

const FRAGMENT: &str = r#"#version 330 core

in vec2 texCoord;
in vec3 worldPosition;
flat in vec3 faceNormal;

uniform sampler2D tile;
uniform vec3 cameraPosition;
uniform bool isWater;
out vec4 color;

void main(){

    vec4 pixel = texture( tile, texCoord );
    if ( pixel.a < 0.1 ) discard;

    vec3 N = normalize( faceNormal );
    vec3 L = normalize( vec3( 0.45, 0.80, -0.65 ));
    vec3 V = normalize( cameraPosition - worldPosition );
    vec3 R = reflect( -L, N );

    vec3 sunlight = vec3( 1.0, 0.97, 0.90 );
    vec3 ambient = vec3( 0.36, 0.40, 0.46 ) * pixel.rgb;
    float facing = max( dot(N, L), 0.0 );
    vec3 diffuse = 0.90 * facing * sunlight * pixel.rgb;

    float shininess  = isWater ? 64.0 : 12.0;
    float strength = isWater ? 0.85 : 0.035;
    float highlight = pow( max( dot(V, R), 0.0), shininess );
    vec3 specular = facing > 0.0 ? strength * highlight * sunlight : vec3(0.0);

    vec3 lit = ambient + diffuse + specular;
    float fog = smoothstep( 30.0, 47.0, distance( worldPosition.xz, cameraPosition.xz ));
    color = vec4( mix( lit, vec3( 0.60, 0.80, 0.96 ), fog ), pixel.a);  
}
"#;

fn shader(kind: u32, source: &str) -> u32 {
    unsafe {
        let id = gl::CreateShader(kind);
        gl::ShaderSource(id, 1, &source.as_ptr().cast(), &(source.len() as i32));
        gl::CompileShader(id);
        let mut ok = 0;
        gl::GetShaderiv(id, gl::COMPILE_STATUS, &mut ok);
        if ok == 0 {
            let mut log = [0u8; 1024];
            gl::GetShaderInfoLog(id, 1024, ptr::null_mut(), log.as_mut_ptr().cast());
            panic!("{}", String::from_utf8_lossy(&log));
        }
        id
    }
}

fn texture(index: usize) -> u32 {
    let image = crate::textures::load(index);
    unsafe {
        let mut id = 0;
        gl::GenTextures(1, &mut id);
        gl::BindTexture(gl::TEXTURE_2D, id);
        gl::TexImage2D(
            gl::TEXTURE_2D,
            0,
            gl::RGBA8 as i32,
            image.width() as i32,
            image.height() as i32,
            0,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            image.as_raw().as_ptr().cast(),
        );
        for parameter in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
            gl::TexParameteri(gl::TEXTURE_2D, parameter, gl::NEAREST as i32);
        }
        for parameter in [gl::TEXTURE_WRAP_S, gl::TEXTURE_WRAP_T] {
            gl::TexParameteri(gl::TEXTURE_2D, parameter, gl::REPEAT as i32);
        }

        id
    }
}

struct GpuChunk {
    vao: u32,
    vbo: u32,
    counts: [i32; TEXTURE_COUNT],
}
impl GpuChunk {
    fn upload(mesh: Mesh) -> Self {
        let vertices = mesh.vertices.as_slice();
        unsafe {
            let (mut vao, mut vbo) = (0, 0);
            gl::GenVertexArrays(1, &mut vao);
            gl::BindVertexArray(vao);

            gl::GenBuffers(1, &mut vbo);
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                std::mem::size_of_val(vertices) as isize,
                vertices.as_ptr().cast(),
                gl::STATIC_DRAW,
            );

            for (index, width, offset) in [(0, 3, 0usize), (1, 2, 3), (2, 3, 5)] {
                gl::EnableVertexAttribArray(index);
                gl::VertexAttribPointer(
                    index,
                    width,
                    gl::FLOAT,
                    gl::FALSE,
                    size_of::<MeshVertex>() as i32,
                    (offset * size_of::<f32>()) as *const _,
                );
            }

            Self {
                vao,
                vbo,
                counts: mesh.counts,
            }
        }
    }
}

impl Drop for GpuChunk {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteBuffers(1, &self.vbo);
            gl::DeleteVertexArrays(1, &self.vao);
        }
    }
}

pub struct Renderer {
    program: u32,
    meshes: BTreeMap<Key, GpuChunk>,
    center: Option<Key>,
    origin: i32,
    camera_position: i32,
    is_water: i32,
    mvp: i32,
    tiles: [u32; TEXTURE_COUNT],
}

impl Renderer {
    pub fn new() -> Self {
        unsafe {
            let program = gl::CreateProgram();
            for id in [
                shader(gl::VERTEX_SHADER, VERTEX),
                shader(gl::FRAGMENT_SHADER, FRAGMENT),
            ] {
                gl::AttachShader(program, id);
                gl::DeleteShader(id);
            }
            gl::LinkProgram(program);

            let mut ok = 0;
            gl::GetProgramiv(program, gl::LINK_STATUS, &mut ok);
            assert_eq!(ok, 1, "Shader link failed");
            gl::UseProgram(program);

            let mvp = gl::GetUniformLocation(program, c"mvp".as_ptr());
            gl::Uniform1i(gl::GetUniformLocation(program, c"tile".as_ptr()), 0);

            let tiles = std::array::from_fn(texture);

            gl::BlendColor(0., 0., 0., 0.56);
            gl::BlendFunc(gl::CONSTANT_ALPHA, gl::ONE_MINUS_CONSTANT_ALPHA);

            gl::Enable(gl::DEPTH_TEST);
            gl::Enable(gl::CULL_FACE);

            gl::ClearColor(0.60, 0.80, 0.96, 1.);

            Self {
                program,
                meshes: BTreeMap::new(),
                center: None,
                origin: gl::GetUniformLocation(program, c"origin".as_ptr()),
                camera_position: gl::GetUniformLocation(program, c"cameraPosition".as_ptr()),
                is_water: gl::GetUniformLocation(program, c"isWater".as_ptr()),
                mvp,
                tiles,
            }
        }
    }

    pub fn sync(&mut self, world: &World) {
        if self.center == Some(world.center) {
            return;
        }

        let [cx, cz] = world.center;

        self.meshes
            .retain(|&[x, z], _| (x - cx).abs() <= RADIUS && (z - cz).abs() <= RADIUS);

        for x in cx - RADIUS..=cx + RADIUS {
            for z in cz - RADIUS..=cz + RADIUS {
                let key = [x, z];
                self.meshes
                    .entry(key)
                    .or_insert_with(|| GpuChunk::upload(world.mesh(key)));
            }
        }
        self.center = Some(world.center);
    }

    pub fn draw(&self, w: i32, h: i32, matrix: glm::Mat4, eye: glm::Vec3) {
        unsafe {
            gl::Viewport(0, 0, w, h);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

            gl::UniformMatrix4fv(self.mvp, 1, gl::FALSE, matrix.as_array().as_ptr().cast());
            gl::Uniform3f(self.camera_position, eye.x, eye.y, eye.z);

            let [cx, cz] = self.center.unwrap();

            // Draw opaque blocks first, then blend water.
            for transparent in [false, true] {
                gl::Uniform1i(self.is_water, transparent as i32);
                if transparent {
                    gl::Enable(gl::BLEND);
                    gl::DepthMask(gl::FALSE);
                }

                for (&[x, z], mesh) in self.meshes.iter() {
                    self.draw_chunk(
                        mesh,
                        ((x - cx) * SIDE as i64) as f32,
                        ((z - cz) * SIDE as i64) as f32,
                        transparent,
                    );
                }
            }

            gl::DepthMask(gl::TRUE);
            gl::Disable(gl::BLEND);
        }
    }

    fn draw_chunk(&self, mesh: &GpuChunk, x: f32, z: f32, transparent: bool) {
        unsafe {
            gl::BindVertexArray(mesh.vao);
            gl::Uniform2f(self.origin, x, z);
            let mut first = 0;

            for (i, &count) in mesh.counts.iter().enumerate() {
                let blend = i == WATER;
                if count > 0 && blend == transparent {
                    gl::BindTexture(gl::TEXTURE_2D, self.tiles[i]);
                    gl::DrawArrays(gl::TRIANGLES, first, count);
                }
                first += count;
            }
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(TEXTURE_COUNT as i32, self.tiles.as_ptr());
            self.meshes.clear();
            gl::DeleteProgram(self.program);
        }
    }
}

pub fn check_frame(w: i32, h: i32) {
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    unsafe {
        gl::ReadPixels(
            0,
            0,
            w,
            h,
            gl::RGBA,
            gl::UNSIGNED_BYTE,
            pixels.as_mut_ptr().cast(),
        );
        assert_eq!(gl::GetError(), gl::NO_ERROR);
    }

    let green = pixels
        .chunks_exact(4)
        .filter(|p| p[1] > p[0] && p[1] > p[2])
        .count();

    let dirt = pixels
        .chunks_exact(4)
        .filter(|p| p[0] > p[1] && p[1] > p[2])
        .count();

    assert!(
        green > 1000 && dirt > 1000,
        "Expected a grass top and earthy sides"
    );

    assert!(
        pixels[pixels.len() - w as usize * 4..]
            .chunks_exact(4)
            .all(|p| p[2] > p[1]),
        "Expected sky above the grass"
    );

    println!("Grass pixels: {green}, dirt pixels: {dirt}");
}
