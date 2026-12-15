//! What crosses to the graphics card: the SPIR-V of the shaders, which build.rs compiles, and the
//! Rust twin of each type that shaders/drawing.vert declares. GLSL shares no code with Rust, so
//! each type is declared twice (ADR 0040), and the tests `criterion_architecture_24_…` compare the
//! layout of each twin with the decorations of the SPIR-V.

/// The SPIR-V of shaders/drawing.vert, as build.rs compiles it.
pub const VERTEX_SHADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/drawing.vert.spv"));

/// The SPIR-V of shaders/drawing.frag, as build.rs compiles it.
pub const FRAGMENT_SHADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/drawing.frag.spv"));

/// The first word of a module of SPIR-V, which also tells its byte order: SPIR-V 1.6, section
/// 3.1, <https://registry.khronos.org/SPIR-V/specs/unified1/SPIRV.html#Magic>.
const MAGIC_NUMBER: u32 = 0x0723_0203;

/// The words of a module of SPIR-V, or `None` for bytes that hold no module. The bytes become
/// words by copy, in the byte order that the magic number shows, so that `include_bytes!` needs
/// no alignment to four bytes and no unsafe cast.
pub fn words(bytes: &[u8]) -> Option<Vec<u32>> {
    let (chunks, rest) = bytes.as_chunks::<4>();
    let first = chunks.first().copied()?;
    let read: fn([u8; 4]) -> u32 = if u32::from_le_bytes(first) == MAGIC_NUMBER {
        u32::from_le_bytes
    } else if u32::from_be_bytes(first) == MAGIC_NUMBER {
        u32::from_be_bytes
    } else {
        return None;
    };
    rest.is_empty()
        .then(|| chunks.iter().copied().map(read).collect())
}

/// One point of a drawing: `Point` of shaders/drawing.vert, an entry of the buffer `Points`. Its
/// alignment is the base alignment that std430 gives the structure, that of its `vec2`.
#[repr(C, align(8))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// In the space of the view.
    pub position: [f32; 2],
    /// The half side of the square of a body, in pixels.
    pub radius: f32,
    /// Red, green, blue and alpha, 8 bits each, red in the lowest byte.
    pub colour: u32,
}

/// The push constants of a draw: `Frame` of shaders/drawing.vert. No array holds it, so its
/// alignment matters to no stride.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    /// The columns of a 2 × 2 matrix, from the space of the view to clip coordinates: GLSL stores
    /// a matrix by columns, as `ColMajor` decorates it.
    pub to_clip: [[f32; 2]; 2],
    /// The size of a pixel in clip coordinates.
    pub clip_per_pixel: [f32; 2],
    /// 0 for a strip of lines, otherwise squares.
    pub squares: u32,
}

// The renderer copies both types as bytes: no padding byte may hold an undefined value.
const _: () = assert!(size_of::<Point>() == 2 * 4 + 4 + 4);
const _: () = assert!(size_of::<Frame>() == 4 * 4 + 2 * 4 + 4);

/// Red, green, blue and alpha, 8 bits each, as `unpackUnorm4x8` reads them: red in the lowest
/// byte, <https://registry.khronos.org/OpenGL-Refpages/gl4/html/unpackUnorm.xhtml>.
pub const fn colour(red: u8, green: u8, blue: u8, alpha: u8) -> u32 {
    u32::from_le_bytes([red, green, blue, alpha])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    /// The instructions of SPIR-V that the test reads, and their numbers: SPIR-V 1.6, section 3.52,
    /// <https://registry.khronos.org/SPIR-V/specs/unified1/SPIRV.html#_instructions_3>.
    const OP_NAME: u32 = 5;
    const OP_MEMBER_NAME: u32 = 6;
    const OP_TYPE_INT: u32 = 21;
    const OP_TYPE_FLOAT: u32 = 22;
    const OP_TYPE_VECTOR: u32 = 23;
    const OP_TYPE_MATRIX: u32 = 24;
    const OP_TYPE_RUNTIME_ARRAY: u32 = 29;
    const OP_TYPE_STRUCT: u32 = 30;
    const OP_DECORATE: u32 = 71;
    const OP_MEMBER_DECORATE: u32 = 72;

    /// The decorations that the test reads: SPIR-V 1.6, section 3.20.
    const ROW_MAJOR: u32 = 4;
    const ARRAY_STRIDE: u32 = 6;
    const MATRIX_STRIDE: u32 = 7;
    const OFFSET: u32 = 35;

    /// A type of the module that a member can hold.
    #[derive(Clone, Copy, Debug)]
    enum Type {
        /// A number: `f` for a float, `u` or `i` for an integer, and its width in bits.
        Scalar(char, u32),
        Vector {
            component: u32,
            count: u32,
        },
        Matrix {
            column: u32,
            count: u32,
        },
        RuntimeArray {
            element: u32,
        },
    }

    /// The types and decorations of a module, by result identifier.
    #[derive(Debug, Default)]
    struct Module {
        names: HashMap<u32, String>,
        member_names: HashMap<(u32, u32), String>,
        /// The members of each structure, by their type.
        structures: HashMap<u32, Vec<u32>>,
        types: HashMap<u32, Type>,
        array_strides: HashMap<u32, u32>,
        offsets: HashMap<(u32, u32), u32>,
        matrix_strides: HashMap<(u32, u32), u32>,
        row_major: HashSet<(u32, u32)>,
    }

    /// A literal string: its bytes in words, the first byte in the lowest, up to a zero byte:
    /// SPIR-V 1.6, section 2.2.1.
    fn string(words: &[u32]) -> String {
        let bytes: Vec<u8> = words
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .take_while(|&byte| byte != 0)
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Reads the module after its header of five words, one instruction at a time: each starts
    /// with its count of words in the high half and its number in the low half (section 2.3).
    fn read(words: &[u32]) -> Module {
        let mut module = Module::default();
        let mut rest = &words[5..];
        while let Some(&first) = rest.first() {
            let (count, opcode) = ((first >> 16) as usize, first & 0xffff);
            assert!(count > 0 && count <= rest.len(), "a truncated instruction");
            let operands = &rest[1..count];
            match (opcode, operands) {
                (OP_NAME, [target, name @ ..]) => {
                    module.names.insert(*target, string(name));
                }
                (OP_MEMBER_NAME, [structure, member, name @ ..]) => {
                    module
                        .member_names
                        .insert((*structure, *member), string(name));
                }
                (OP_TYPE_INT, [result, width, signedness]) => {
                    let kind = if *signedness == 0 { 'u' } else { 'i' };
                    module.types.insert(*result, Type::Scalar(kind, *width));
                }
                (OP_TYPE_FLOAT, [result, width, ..]) => {
                    module.types.insert(*result, Type::Scalar('f', *width));
                }
                (OP_TYPE_VECTOR, [result, component, count]) => {
                    let (component, count) = (*component, *count);
                    module
                        .types
                        .insert(*result, Type::Vector { component, count });
                }
                (OP_TYPE_MATRIX, [result, column, count]) => {
                    let (column, count) = (*column, *count);
                    module.types.insert(*result, Type::Matrix { column, count });
                }
                (OP_TYPE_RUNTIME_ARRAY, [result, element]) => {
                    let element = *element;
                    module.types.insert(*result, Type::RuntimeArray { element });
                }
                (OP_TYPE_STRUCT, [result, members @ ..]) => {
                    module.structures.insert(*result, members.to_vec());
                }
                (OP_DECORATE, [target, ARRAY_STRIDE, stride]) => {
                    module.array_strides.insert(*target, *stride);
                }
                (OP_MEMBER_DECORATE, [structure, member, OFFSET, offset]) => {
                    module.offsets.insert((*structure, *member), *offset);
                }
                (OP_MEMBER_DECORATE, [structure, member, MATRIX_STRIDE, stride]) => {
                    module.matrix_strides.insert((*structure, *member), *stride);
                }
                (OP_MEMBER_DECORATE, [structure, member, ROW_MAJOR]) => {
                    module.row_major.insert((*structure, *member));
                }
                _ => {}
            }
            rest = &rest[count..];
        }
        module
    }

    /// The shape of a type, as both sides name it: `f32`, `vec2<f32>`, `mat2x2<f32>` for a matrix
    /// of 2 columns of 2 rows, with its size in bytes and its base alignment under std430:
    /// OpenGL 4.6, section 7.6.2.2, <https://registry.khronos.org/OpenGL/specs/gl/glspec46.core.pdf>.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Shape {
        name: String,
        size: u32,
        alignment: u32,
    }

    impl Module {
        /// The shape of the type `id`; for a matrix, with the stride of its columns `stride`.
        fn shape(&self, id: u32, stride: Option<u32>) -> Option<Shape> {
            match *self.types.get(&id)? {
                Type::Scalar(kind, width) => Some(Shape {
                    name: format!("{kind}{width}"),
                    size: width / 8,
                    alignment: width / 8,
                }),
                Type::Vector { component, count } => {
                    let component = self.shape(component, None)?;
                    Some(Shape {
                        name: format!("vec{count}<{}>", component.name),
                        size: count * component.size,
                        // A vector of three components aligns as one of four.
                        alignment: count.next_power_of_two() * component.alignment,
                    })
                }
                Type::Matrix { column, count } => {
                    let column = self.shape(column, None)?;
                    let rows = column
                        .name
                        .strip_prefix("vec")?
                        .split_once('<')?
                        .0
                        .to_owned();
                    let component = column.name.split_once('<')?.1.trim_end_matches('>');
                    Some(Shape {
                        name: format!("mat{count}x{rows}<{component}>"),
                        size: count * stride?,
                        alignment: column.alignment,
                    })
                }
                Type::RuntimeArray { .. } => None,
            }
        }

        /// The members of the structure `structure`, in their sequence.
        fn members(&self, structure: u32) -> Vec<ShaderMember> {
            self.structures[&structure]
                .iter()
                .zip(0..)
                .map(|(member_type, member)| {
                    let matrix_stride = self.matrix_strides.get(&(structure, member)).copied();
                    ShaderMember {
                        name: self.member_names[&(structure, member)].clone(),
                        offset: self.offsets.get(&(structure, member)).copied(),
                        shape: self.shape(*member_type, matrix_stride),
                        matrix_stride,
                        row_major: self.row_major.contains(&(structure, member)),
                    }
                })
                .collect()
        }

        /// The structure that the shader names `name` and decorates with offsets: a structure
        /// that a shader copies into a variable of its own appears a second time, with none.
        fn decorated_structure(&self, name: &str) -> u32 {
            let found: Vec<u32> = self
                .structures
                .keys()
                .copied()
                .filter(|structure| self.names.get(structure).map(String::as_str) == Some(name))
                .filter(|structure| self.offsets.contains_key(&(*structure, 0)))
                .collect();
            assert_eq!(
                found.len(),
                1,
                "one decorated structure `{name}`: {found:?}"
            );
            found[0]
        }

        /// The runtime array whose entries are the structure `structure`: its stride, and its
        /// offset in the block that holds it, whose start is the start of the buffer.
        fn array_of(&self, structure: u32) -> Option<ArrayOf> {
            let (array, _) = self.types.iter().find(
                |(_, kind)| matches!(kind, Type::RuntimeArray { element } if *element == structure),
            )?;
            let offset_in_block = self.structures.iter().find_map(|(block, members)| {
                let member = members.iter().position(|member| member == array)?;
                self.offsets
                    .get(&(*block, u32::try_from(member).ok()?))
                    .copied()
            });
            Some(ArrayOf {
                stride: self.array_strides.get(array).copied(),
                offset_in_block,
            })
        }
    }

    /// The runtime array that holds a structure, as the shader decorates it.
    #[derive(Clone, Copy, Debug)]
    struct ArrayOf {
        stride: Option<u32>,
        offset_in_block: Option<u32>,
    }

    /// One member of a structure, as the shader decorates it.
    #[derive(Debug)]
    struct ShaderMember {
        name: String,
        offset: Option<u32>,
        shape: Option<Shape>,
        matrix_stride: Option<u32>,
        row_major: bool,
    }

    /// The shape of a Rust type that crosses to a shader, named as the shader names its twin. A
    /// nested array is a matrix, an array of columns, as `Frame::to_clip` is; the stride of its
    /// columns follows from the type of a column.
    trait Shaped {
        fn shape() -> (String, Option<usize>);
    }

    macro_rules! shaped {
        ($($type:ty => $name:literal),* $(,)?) => {
            $(impl Shaped for $type {
                fn shape() -> (String, Option<usize>) {
                    ($name.to_owned(), None)
                }
            })*
        };
    }
    shaped!(f32 => "f32", u32 => "u32", i32 => "i32", [u8; 3] => "[u8; 3]");

    impl<const COUNT: usize> Shaped for [f32; COUNT] {
        fn shape() -> (String, Option<usize>) {
            (format!("vec{COUNT}<f32>"), None)
        }
    }

    impl<const ROWS: usize, const COLUMNS: usize> Shaped for [[f32; ROWS]; COLUMNS] {
        fn shape() -> (String, Option<usize>) {
            (
                format!("mat{COLUMNS}x{ROWS}<f32>"),
                Some(size_of::<[f32; ROWS]>()),
            )
        }
    }

    /// The shape of a field, from the type that the field holds.
    fn shape_of<T: Shaped>(_: &T) -> (String, Option<usize>) {
        T::shape()
    }

    /// One field of a Rust type.
    struct RustMember {
        name: &'static str,
        offset: usize,
        shape: String,
        matrix_stride: Option<usize>,
    }

    /// The layout of a Rust type, from `size_of`, `align_of`, `offset_of!` and the types of its
    /// fields.
    struct RustLayout {
        name: &'static str,
        size: usize,
        align: usize,
        members: Vec<RustMember>,
    }

    /// The layout of the type `$type` and of its fields `$field`.
    macro_rules! rust_layout {
        ($type:ty { $($field:ident),* $(,)? }) => {{
            let value = <$type>::default();
            RustLayout {
                name: stringify!($type),
                size: size_of::<$type>(),
                align: align_of::<$type>(),
                members: vec![$({
                    let (shape, matrix_stride) = shape_of(&value.$field);
                    RustMember {
                        name: stringify!($field),
                        offset: std::mem::offset_of!($type, $field),
                        shape,
                        matrix_stride,
                    }
                }),*],
            }
        }};
    }

    /// The differences between a Rust type and its twin in the shader, one line each.
    ///
    /// For each member of the shader: its offset; its shape, the type of its numbers included;
    /// for a matrix, its stride and its order, by columns as the Rust twin stores it. For an entry
    /// of an array: its alignment against the base alignment of std430, the largest of its
    /// members, so that a Rust array spaces its entries as the buffer does; its size against the
    /// stride of the array; and the offset of the array in its block against 0, since the
    /// renderer copies a Rust array to the start of the buffer: the entry i then starts at
    /// i × `size_of` in both. For a block that no array holds: its size against the end of its
    /// last member.
    fn differences(
        rust: &RustLayout,
        shader: &[ShaderMember],
        array: Option<ArrayOf>,
    ) -> Vec<String> {
        let mut found = Vec::new();
        let mut differ = |what: String, rust: Option<String>, shader: Option<String>| {
            if rust != shader {
                found.push(format!("{what}: Rust {rust:?}, shader {shader:?}"));
            }
        };
        let text = |value: usize| Some(value.to_string());
        let decorated = |value: Option<u32>| value.map(|value| value.to_string());
        for member in shader {
            let twin = rust.members.iter().find(|field| field.name == member.name);
            let name = format!("{}.{}", rust.name, member.name);
            differ(
                format!("offset of {name}"),
                twin.and_then(|field| text(field.offset)),
                decorated(member.offset),
            );
            differ(
                format!("shape of {name}"),
                twin.map(|field| field.shape.clone()),
                member.shape.as_ref().map(|shape| shape.name.clone()),
            );
            differ(
                format!("matrix stride of {name}"),
                twin.and_then(|field| field.matrix_stride.and_then(text)),
                decorated(member.matrix_stride),
            );
            if member.row_major {
                differ(
                    format!("order of {name}"),
                    Some("columns".to_owned()),
                    Some("rows".to_owned()),
                );
            }
        }
        if let Some(array) = array {
            let alignment = shader
                .iter()
                .map(|member| member.shape.as_ref().map(|shape| shape.alignment))
                .try_fold(0, |largest, alignment| Some(largest.max(alignment?)));
            differ(
                format!("alignment of {}", rust.name),
                text(rust.align),
                decorated(alignment),
            );
            differ(
                format!("size of {}", rust.name),
                text(rust.size),
                decorated(array.stride),
            );
            differ(
                format!("offset of the array of {} in its buffer", rust.name),
                text(0),
                decorated(array.offset_in_block),
            );
        } else {
            let end = shader
                .last()
                .and_then(|last| Some(last.offset? + last.shape.as_ref()?.size));
            differ(
                format!("size of {}", rust.name),
                text(rust.size),
                decorated(end),
            );
        }
        found
    }

    fn vertex_shader() -> Module {
        read(&words(VERTEX_SHADER).expect("the vertex shader is SPIR-V"))
    }

    fn point_layout() -> RustLayout {
        rust_layout!(Point {
            position,
            radius,
            colour
        })
    }

    fn frame_layout() -> RustLayout {
        rust_layout!(Frame {
            to_clip,
            clip_per_pixel,
            squares
        })
    }

    /// The differences of `Point` with the shader `module`.
    fn point_differences(module: &Module, rust: &RustLayout) -> Vec<String> {
        let point = module.decorated_structure("Point");
        differences(rust, &module.members(point), module.array_of(point))
    }

    /// The differences of `Frame` with the shader `module`.
    fn frame_differences(module: &Module, rust: &RustLayout) -> Vec<String> {
        let frame = module.decorated_structure("Frame");
        differences(rust, &module.members(frame), None)
    }

    /// CRITERION-ARCHITECTURE-24 (ADR 0025, ADR 0040): each type that crosses to the shaders lays
    /// out as the shader decorates its twin. `Point`, an entry of the runtime array of the buffer
    /// `Points`, against the decorations `Offset` of its members, `ArrayStride` of the array and
    /// `Offset` of the array in its block, and against the alignment of std430; `Frame`, the push
    /// constants, against the decorations `Offset`, `MatrixStride` and `RowMajor` of its members,
    /// a matrix by rows refused rather than handled. Both against the types of their members.
    /// Zero differences.
    #[test]
    fn criterion_architecture_24_each_type_exchanged_with_a_shader_lays_out_as_its_decorations() {
        let module = vertex_shader();
        let point = module.decorated_structure("Point");
        assert!(
            module
                .array_of(point)
                .is_some_and(|array| array.stride.is_some()),
            "the array of points has a stride"
        );
        let found = [
            point_differences(&module, &point_layout()),
            frame_differences(&module, &frame_layout()),
        ]
        .concat();
        assert_eq!(found, Vec::<String>::new());
        assert!(
            words(FRAGMENT_SHADER).is_some(),
            "the fragment shader is SPIR-V"
        );
    }

    /// A witness of CRITERION-ARCHITECTURE-24, for the offsets: a twin of `Point` whose field
    /// `radius` starts one byte late, with the same size, gives exactly one difference.
    #[test]
    fn criterion_architecture_24_a_field_shifted_by_one_byte_gives_one_difference() {
        #[repr(C, align(8))]
        #[derive(Clone, Copy, Default)]
        struct Shifted {
            position: [f32; 2],
            gap: u8,
            radius: [u8; 3],
            colour: u32,
        }
        let mut found = point_differences(
            &vertex_shader(),
            &rust_layout!(Shifted {
                position,
                radius,
                colour
            }),
        );
        // Its bytes also make it another type, which the witness of the types counts.
        found.retain(|difference| !difference.starts_with("shape of"));
        assert_eq!(
            found,
            ["offset of Shifted.radius: Rust Some(\"9\"), shader Some(\"8\")"]
        );
    }

    /// A witness for the stride: a twin of `Point` with one more field than the shader reads, so
    /// one entry longer than the stride of the array.
    #[test]
    fn criterion_architecture_24_an_entry_longer_than_the_stride_gives_one_difference() {
        #[repr(C, align(8))]
        #[derive(Clone, Copy, Default)]
        struct Longer {
            position: [f32; 2],
            radius: f32,
            colour: u32,
            extra: [f32; 2],
        }
        let found = point_differences(
            &vertex_shader(),
            &rust_layout!(Longer {
                position,
                radius,
                colour
            }),
        );
        assert_eq!(
            found,
            ["size of Longer: Rust Some(\"24\"), shader Some(\"16\")"]
        );
    }

    /// A witness for the alignment: a twin of `Point` without the alignment of its `vec2`.
    #[test]
    fn criterion_architecture_24_an_entry_aligned_below_std430_gives_one_difference() {
        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        struct Unaligned {
            position: [f32; 2],
            radius: f32,
            colour: u32,
        }
        let found = point_differences(
            &vertex_shader(),
            &rust_layout!(Unaligned {
                position,
                radius,
                colour
            }),
        );
        assert_eq!(
            found,
            ["alignment of Unaligned: Rust Some(\"4\"), shader Some(\"8\")"]
        );
    }

    /// A witness for the types: a twin of `Point` whose radius is an integer of the same size,
    /// where the shader reads a float.
    #[test]
    fn criterion_architecture_24_an_integer_for_a_float_gives_one_difference() {
        #[repr(C, align(8))]
        #[derive(Clone, Copy, Default)]
        struct Integral {
            position: [f32; 2],
            radius: u32,
            colour: u32,
        }
        let found = point_differences(
            &vertex_shader(),
            &rust_layout!(Integral {
                position,
                radius,
                colour
            }),
        );
        assert_eq!(
            found,
            ["shape of Integral.radius: Rust Some(\"u32\"), shader Some(\"f32\")"]
        );
    }

    /// The structure `Frame` of the vertex shader, with `plant` applied to its decorations.
    fn planted(plant: impl FnOnce(&mut Module, u32)) -> Module {
        let mut module = vertex_shader();
        let frame = module.decorated_structure("Frame");
        plant(&mut module, frame);
        module
    }

    /// A witness for the matrix stride: the shader decorates `to_clip`, the member 0 of `Frame`,
    /// with columns 16 bytes apart, as std140 would, its offsets left as they are.
    #[test]
    fn criterion_architecture_24_a_matrix_stride_of_std140_gives_one_difference() {
        let module = planted(|module, frame| {
            module.matrix_strides.insert((frame, 0), 16);
        });
        let found = frame_differences(&module, &frame_layout());
        assert_eq!(
            found,
            ["matrix stride of Frame.to_clip: Rust Some(\"8\"), shader Some(\"16\")"]
        );
    }

    /// A witness for the order of a matrix: the shader decorates `to_clip` with `RowMajor`.
    #[test]
    fn criterion_architecture_24_a_matrix_by_rows_gives_one_difference() {
        let module = planted(|module, frame| {
            module.row_major.insert((frame, 0));
        });
        let found = frame_differences(&module, &frame_layout());
        assert_eq!(
            found,
            ["order of Frame.to_clip: Rust Some(\"columns\"), shader Some(\"rows\")"]
        );
    }

    /// A witness for the start of the array: the shader puts the array of points 16 bytes into
    /// its buffer, where the renderer copies the first point to byte 0.
    #[test]
    fn criterion_architecture_24_an_array_after_the_start_of_its_buffer_gives_one_difference() {
        let mut module = vertex_shader();
        let point = module.decorated_structure("Point");
        let array = module
            .types
            .iter()
            .find(|(_, kind)| matches!(kind, Type::RuntimeArray { element } if *element == point))
            .map(|(array, _)| *array)
            .expect("an array of points");
        let block = module
            .structures
            .iter()
            .find_map(|(block, members)| members.contains(&array).then_some(*block))
            .expect("the block of the array");
        module.offsets.insert((block, 0), 16);
        let found = point_differences(&module, &point_layout());
        assert_eq!(
            found,
            ["offset of the array of Point in its buffer: Rust Some(\"0\"), shader Some(\"16\")"]
        );
    }

    /// A witness for the size of a block: a twin of `Frame` with one more field than the push
    /// constants hold.
    #[test]
    fn criterion_architecture_24_a_block_longer_than_the_shader_reads_gives_one_difference() {
        #[repr(C)]
        #[derive(Clone, Copy, Default)]
        struct Longer {
            to_clip: [[f32; 2]; 2],
            clip_per_pixel: [f32; 2],
            squares: u32,
            extra: u32,
        }
        let module = vertex_shader();
        let frame = module.decorated_structure("Frame");
        let found = differences(
            &rust_layout!(Longer {
                to_clip,
                clip_per_pixel,
                squares
            }),
            &module.members(frame),
            None,
        );
        assert_eq!(
            found,
            ["size of Longer: Rust Some(\"32\"), shader Some(\"28\")"]
        );
    }
}
