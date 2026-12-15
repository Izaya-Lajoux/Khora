// The fragments of a drawing: the colour of their point, with the corners of each square cut
// away, so that a body draws as a disc.
#version 450

layout(location = 0) in vec4 colour;
layout(location = 1) in vec2 corner;

layout(location = 0) out vec4 fragment_colour;

void main() {
    if (dot(corner, corner) > 1.0) {
        discard;
    }
    fragment_colour = colour;
}
