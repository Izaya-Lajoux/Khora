// The vertices of a drawing: each reads its point from the buffer `Points` by its index, so that
// the same points draw the trail as a strip of lines and the bodies as small squares.
// Each type that crosses from Rust has its twin in src/layout.rs, and the test
// criterion_architecture_24 compares the two layouts.
#version 450

// One point of a drawing.
struct Point {
    // In the space of the view: the square [-1, 1]² holds the scene, east then north.
    vec2 position;
    // The half side of the square of a body, in pixels; a point of the trail ignores it.
    float radius;
    // Red, green, blue and alpha, 8 bits each, red in the lowest byte, as unpackUnorm4x8 reads.
    uint colour;
};

// std430: https://registry.khronos.org/OpenGL/specs/gl/glspec46.core.pdf#section.7.6.2.2
layout(set = 0, binding = 0, std430) readonly buffer Points {
    Point points[];
};

// Push constants take the std430 layout: GL_KHR_vulkan_glsl,
// https://github.com/KhronosGroup/GLSL/blob/main/extensions/khr/GL_KHR_vulkan_glsl.txt
layout(push_constant, std430) uniform Frame {
    // From the space of the view to clip coordinates: it fits the square into the window and turns
    // north up, since the y axis of Vulkan points down.
    mat2 to_clip;
    // The size of a pixel in clip coordinates, along x then y.
    vec2 clip_per_pixel;
    // 0 for a strip of lines, one vertex per point; otherwise squares, six vertices per point.
    uint squares;
} frame;

layout(location = 0) out vec4 colour;
// Where the fragment lies in its square, from -1 to 1 on each axis; 0 on a line.
layout(location = 1) out vec2 corner;

// The two triangles of a square.
const vec2 CORNERS[6] = vec2[6](
    vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
    vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0)
);

void main() {
    if (frame.squares == 0u) {
        Point point = points[gl_VertexIndex];
        gl_Position = vec4(frame.to_clip * point.position, 0.0, 1.0);
        colour = unpackUnorm4x8(point.colour);
        corner = vec2(0.0);
    } else {
        Point point = points[gl_VertexIndex / 6];
        corner = CORNERS[gl_VertexIndex % 6];
        vec2 centre = frame.to_clip * point.position;
        gl_Position = vec4(centre + corner * point.radius * frame.clip_per_pixel, 0.0, 1.0);
        colour = unpackUnorm4x8(point.colour);
    }
}
