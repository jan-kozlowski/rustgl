#version 460

layout(location = 0) in vec4 in_position;
layout(location = 1) in vec3 in_color;

out vec3 color;

layout(row_major) uniform TransBlock {
    mat4 model;
    mat4 view;
    mat4 projection;
    mat4 view_projection;
    vec4 eyepos;
} trb;

void main() {
    gl_Position = trb.view_projection * (trb.model * in_position);
    color = in_color;
}
