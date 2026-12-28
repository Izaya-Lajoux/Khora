//! The pipelines, made once with the device and destroyed with it: the render pass of one
//! subpass, the layout of the descriptors and the pipeline layout, and the two pipelines, strips
//! of lines and triangles, which share the shaders of src/layout.rs. The shader modules live only
//! while the pipelines are made.

use super::device::Gpu;
use super::{Error, failed};
use crate::layout::{FRAGMENT_SHADER, Frame, VERTEX_SHADER, words};
use ash::vk;

/// The render pass, the layouts and the pipelines: null until made.
#[derive(Default)]
pub(super) struct Pipelines {
    pub(super) render_pass: vk::RenderPass,
    pub(super) descriptor_set_layout: vk::DescriptorSetLayout,
    pub(super) pipeline_layout: vk::PipelineLayout,
    /// The strips of lines of the trail, then the squares of the bodies.
    pub(super) lines: vk::Pipeline,
    pub(super) squares: vk::Pipeline,
}

impl Gpu {
    /// One subpass that clears the image and leaves it ready to present.
    pub(super) fn create_render_pass(&mut self) -> Result<(), Error> {
        let attachments = [vk::AttachmentDescription::default()
            .format(self.format.format)
            .samples(vk::SampleCountFlags::TYPE_1)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .stencil_load_op(vk::AttachmentLoadOp::DONT_CARE)
            .stencil_store_op(vk::AttachmentStoreOp::DONT_CARE)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .final_layout(vk::ImageLayout::PRESENT_SRC_KHR)];
        let colour_attachments = [vk::AttachmentReference::default()
            .attachment(0)
            .layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)];
        let subpasses = [vk::SubpassDescription::default()
            .pipeline_bind_point(vk::PipelineBindPoint::GRAPHICS)
            .color_attachments(&colour_attachments)];
        // The image that the semaphore of acquisition guards is written only once acquired:
        // https://docs.vulkan.org/guide/latest/synchronization_examples.html#swapchain-image-acquire-and-present
        let dependencies = [vk::SubpassDependency::default()
            .src_subpass(vk::SUBPASS_EXTERNAL)
            .dst_subpass(0)
            .src_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_stage_mask(vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
            .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)];
        let create_info = vk::RenderPassCreateInfo::default()
            .attachments(&attachments)
            .subpasses(&subpasses)
            .dependencies(&dependencies);
        // SAFETY: the device lives; the descriptions live through the call.
        self.pipelines.render_pass = unsafe { self.device.create_render_pass(&create_info, None) }
            .map_err(failed("create its render pass"))?;
        Ok(())
    }

    /// The layouts and the two pipelines, which share the shaders: strips of lines and triangles.
    pub(super) fn create_pipelines(&mut self) -> Result<(), Error> {
        let bindings = [vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::VERTEX)];
        let push_constants = [vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX)
            .offset(0)
            .size(size_of::<Frame>() as u32)];
        let vertex_words = words(VERTEX_SHADER)
            .ok_or_else(|| Error("the vertex shader is no SPIR-V".to_owned()))?;
        let fragment_words = words(FRAGMENT_SHADER)
            .ok_or_else(|| Error("the fragment shader is no SPIR-V".to_owned()))?;
        // SAFETY: the device lives; every description lives through its call; the modules are
        // destroyed once the pipelines that use them exist.
        unsafe {
            self.pipelines.descriptor_set_layout = self
                .device
                .create_descriptor_set_layout(
                    &vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings),
                    None,
                )
                .map_err(failed("create its layout of descriptors"))?;
            let set_layouts = [self.pipelines.descriptor_set_layout];
            self.pipelines.pipeline_layout = self
                .device
                .create_pipeline_layout(
                    &vk::PipelineLayoutCreateInfo::default()
                        .set_layouts(&set_layouts)
                        .push_constant_ranges(&push_constants),
                    None,
                )
                .map_err(failed("create its pipeline layout"))?;
            let vertex = self
                .device
                .create_shader_module(
                    &vk::ShaderModuleCreateInfo::default().code(&vertex_words),
                    None,
                )
                .map_err(failed("load the vertex shader"))?;
            let fragment = self.device.create_shader_module(
                &vk::ShaderModuleCreateInfo::default().code(&fragment_words),
                None,
            );
            let pipelines = fragment
                .map_err(failed("load the fragment shader"))
                .and_then(|fragment| {
                    let pipelines = self.create_pipelines_with(vertex, fragment);
                    self.device.destroy_shader_module(fragment, None);
                    pipelines
                });
            self.device.destroy_shader_module(vertex, None);
            [self.pipelines.lines, self.pipelines.squares] = pipelines?;
        }
        Ok(())
    }

    fn create_pipelines_with(
        &self,
        vertex: vk::ShaderModule,
        fragment: vk::ShaderModule,
    ) -> Result<[vk::Pipeline; 2], Error> {
        let stages = [
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::VERTEX)
                .module(vertex)
                .name(c"main"),
            vk::PipelineShaderStageCreateInfo::default()
                .stage(vk::ShaderStageFlags::FRAGMENT)
                .module(fragment)
                .name(c"main"),
        ];
        // The shader reads its points from the buffer: no vertex attribute.
        let vertex_input = vk::PipelineVertexInputStateCreateInfo::default();
        let assemblies = [
            vk::PrimitiveTopology::LINE_STRIP,
            vk::PrimitiveTopology::TRIANGLE_LIST,
        ]
        .map(|topology| vk::PipelineInputAssemblyStateCreateInfo::default().topology(topology));
        // One viewport and one scissor, set at each frame to the size of the swapchain.
        let viewport = vk::PipelineViewportStateCreateInfo::default()
            .viewport_count(1)
            .scissor_count(1);
        let dynamic_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let dynamic = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic_states);
        let rasterization = vk::PipelineRasterizationStateCreateInfo::default()
            .polygon_mode(vk::PolygonMode::FILL)
            .cull_mode(vk::CullModeFlags::NONE)
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .line_width(1.0);
        let multisample = vk::PipelineMultisampleStateCreateInfo::default()
            .rasterization_samples(vk::SampleCountFlags::TYPE_1);
        // Blending by the alpha of the source, so that the trail lies under the bodies.
        let blends = [vk::PipelineColorBlendAttachmentState::default()
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ZERO)
            .alpha_blend_op(vk::BlendOp::ADD)
            .color_write_mask(vk::ColorComponentFlags::RGBA)];
        let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&blends);
        let create_infos = assemblies.each_ref().map(|assembly| {
            vk::GraphicsPipelineCreateInfo::default()
                .stages(&stages)
                .vertex_input_state(&vertex_input)
                .input_assembly_state(assembly)
                .viewport_state(&viewport)
                .rasterization_state(&rasterization)
                .multisample_state(&multisample)
                .color_blend_state(&blend)
                .dynamic_state(&dynamic)
                .layout(self.pipelines.pipeline_layout)
                .render_pass(self.pipelines.render_pass)
                .subpass(0)
        });
        // SAFETY: the device, the layout, the render pass and the modules live; the descriptions
        // live through the call. A pipeline made before a failure is destroyed.
        unsafe {
            match self.device.create_graphics_pipelines(
                vk::PipelineCache::null(),
                &create_infos,
                None,
            ) {
                Ok(pipelines) => match <[vk::Pipeline; 2]>::try_from(pipelines) {
                    Ok(pipelines) => Ok(pipelines),
                    Err(pipelines) => {
                        for pipeline in pipelines {
                            self.device.destroy_pipeline(pipeline, None);
                        }
                        Err(Error("Vulkan made other than two pipelines".to_owned()))
                    }
                },
                Err((pipelines, result)) => {
                    for pipeline in pipelines {
                        self.device.destroy_pipeline(pipeline, None);
                    }
                    Err(failed("create its pipelines")(result))
                }
            }
        }
    }
}
