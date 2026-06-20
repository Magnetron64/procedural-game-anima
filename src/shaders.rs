use glsl_compiler::glsl;
use sdl3::gpu::{Device, Shader, ShaderFormat};

pub fn get_vs(device: &Device) -> Shader {
    device
        .create_shader()
        .with_code(
            ShaderFormat::SPIRV,
            glsl! {type = Vertex, code ={

                #version 450

                layout(set = 1, binding = 0) uniform Constants{
                    mat4 view;
                    mat4 proj;
                    mat4 model;
                    vec4 cam_pos;
                };


                layout(set = 0, binding = 0) buffer Positions{
                    uint pos_size;
                    vec4 positions[];
                };

                layout(location = 0) out vec3 fragPos;
                layout(location = 1) out vec3 cam;

                void main(){


                    gl_Position = proj * view * model * vec4(positions[gl_VertexIndex].xyz, 1.0);
                    fragPos = positions[gl_VertexIndex].xyz;


                    cam = cam_pos.xyz;


                }

            }},
            sdl3::gpu::ShaderStage::Vertex,
        )
        .with_storage_buffers(2)
        .with_uniform_buffers(1)
        .build()
        .unwrap()
}

pub fn get_fs(device: &Device) -> Shader {
    device
        .create_shader()
        .with_code(
            ShaderFormat::SPIRV,
            glsl! {type = Fragment, code ={
                #version 450

                layout(location = 0) out vec4 fragColor;
                layout(location = 0) in vec3 fragPos;
                layout(location = 1) in vec3 cam;

                void main() {
                    vec3 lightPos = vec3(10.0, 100.0, 10.0);
                    vec3 toLight = lightPos - fragPos;
                    float dist = length(toLight);
                    vec3 lightDir = toLight / dist;
                    vec3 billboardNormal = normalize(cam - fragPos);

                    float NdotL = max(dot(billboardNormal, lightDir), 0.0);
                    float attenuation = 1.0 / (1.0 + 0.1 * dist + 0.01 * dist * dist) * 2; // distance falloff
                    float lightLevel = 0.1 + 0.1 * NdotL * attenuation *100.0;

                    vec3 baseColor = vec3(0.1, (fragPos.y)/64.0, 0.1);
                    fragColor = vec4(baseColor + lightLevel, 1.0);
                }
            }},
            sdl3::gpu::ShaderStage::Fragment,
        )
        .build()
        .unwrap()
}
