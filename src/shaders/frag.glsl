#version 460

in vec3 color;

out ve4 out_color;

void main() {
    out_color = vec4(color, 1.);
}
