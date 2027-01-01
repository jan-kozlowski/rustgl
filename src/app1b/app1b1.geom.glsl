#version 460

layout(triangles) in;
layout(triangle_strip, max_vertices = 3) out;

in Vertex {
    vec3 color;
    vec3 position;
} in_vertex[];

out FVertex {
    vec3 color;
    vec3 position;
    vec3 normal;
} out_fvertex;

void main() {
    vec3 v1 = in_vertex[1].position - in_vertex[0].position;
    vec3 v2 = in_vertex[2].position - in_vertex[0].position;
    vec3 nv = normalize(cross(v1, v2) ;

    for (int i = 0; i < 3; i++) {
        gl_Position = gl_in[i].gl_Position;
        out_fvertex.position = in_vertex[i].position;
        out_fvertex.normal = nv;
        out_fvertex.color = in_vertex[i].color;
        EmitVertex();
    }

    EndPrimitive();
}
