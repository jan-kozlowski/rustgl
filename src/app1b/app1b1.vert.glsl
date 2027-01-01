#version 460

layout(location = 0) in vec4 in_position;
layout(location = 1) in vec3 in_color;

out Vertex {
    vec3 color;
    vec3 position;
} out_vertex;

layout(row_major) uniform TransBlock {
    mat4 model;
    mat4 view;
    mat4 projection;
    mat4 view_projection;
    vec4 eyepos;
} trb;

void main() {
    vec4 pos = trb.model * in_position;
    out_vertex.position = pos.xyz / pos.w;
    out_vertex.color = in_color;
    gl_Position = trb.view_projection * pos;
}
