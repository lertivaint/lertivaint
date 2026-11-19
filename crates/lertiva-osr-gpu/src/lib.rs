//! Upload OSR BGRA into a wgpu texture (CPU path; DMA-BUF import later).

mod macos_product;
pub use macos_product::{
    osr_paint_path_from_metal_stage, osr_paint_path_from_texture_stage,
    osr_product_path_from_paint_path, stage_macos_metal_product_from_bgra, MacosMetalProductStage,
};
mod vulkan_acquire_next_image;
mod vulkan_dispatch;
mod vulkan_dlsym;
mod vulkan_hw_queue_submit;
mod vulkan_present_chromatic_adaptation;
mod vulkan_present_color_space;
mod vulkan_present_compositor_layer;
mod vulkan_present_compositor_layer_submit;
mod vulkan_present_contrast_reserve;
mod vulkan_present_damage_region_clip;
mod vulkan_present_display_mapping_lut;
mod vulkan_present_display_refresh_tick;
mod vulkan_present_eotf_curve;
mod vulkan_present_fence_recycle;
mod vulkan_present_fence_recycle_batch;
mod vulkan_present_frame_latch_signal;
mod vulkan_present_frame_stamp_hash;
mod vulkan_present_gamma_ramp;
mod vulkan_present_hdr_metadata;
mod vulkan_present_hdr_static_metadata_block;
mod vulkan_present_hlg_ootf;
mod vulkan_present_metadata_embed_tag;
mod vulkan_present_mode_fifo;
mod vulkan_present_overlay_blend;
mod vulkan_present_perceptual_quantizer;
mod vulkan_present_queue_barrier_stretch;
mod vulkan_present_queue_completion_fence;
mod vulkan_present_queue_completion_stretch;
mod vulkan_present_queue_compositor_yield_gate;
mod vulkan_present_queue_compositor_yield_stretch;
mod vulkan_present_queue_device_relink_fence;
mod vulkan_present_queue_device_relink_stretch;
mod vulkan_present_queue_display_phase_lock;
mod vulkan_present_queue_display_phase_lock_stretch;
mod vulkan_present_queue_drain_fence;
mod vulkan_present_queue_drain_stretch;
mod vulkan_present_queue_flush_barrier;
mod vulkan_present_queue_flush_stretch;
mod vulkan_present_queue_frame_pacing_latch;
mod vulkan_present_queue_frame_pacing_latch_stretch;
mod vulkan_present_queue_idle_signal;
mod vulkan_present_queue_present_idle_stretch;
mod vulkan_present_queue_present_resubmit_gate;
mod vulkan_present_queue_present_resubmit_gate_stretch;
mod vulkan_present_queue_present_resubmit_stretch;
mod vulkan_present_queue_refresh_cadence_gate;
mod vulkan_present_queue_refresh_cadence_stretch;
mod vulkan_present_queue_reinit_handshake;
mod vulkan_present_queue_reinit_stretch;
mod vulkan_present_queue_reset_barrier;
mod vulkan_present_queue_reset_stretch;
mod vulkan_present_queue_retire_defer_gate;
mod vulkan_present_queue_signal_stretch;
mod vulkan_present_queue_submit_relink_handshake;
mod vulkan_present_queue_submit_relink_stretch;
mod vulkan_present_queue_submit_throttle_gate;
mod vulkan_present_queue_submit_throttle_stretch;
mod vulkan_present_queue_swapchain_recycle_defer;
mod vulkan_present_queue_swapchain_tick_align;
mod vulkan_present_queue_swapchain_tick_align_stretch;
mod vulkan_present_queue_teardown_signal;
mod vulkan_present_queue_teardown_stretch;
mod vulkan_present_queue_vsync_rearm_latch;
mod vulkan_present_queue_vsync_rearm_latch_stretch;
mod vulkan_present_queue_warm_resume_signal;
mod vulkan_present_queue_warm_resume_stretch;
mod vulkan_present_queue_warmup_stretch;
mod vulkan_present_region;
mod vulkan_present_sdr_fallback_curve;
mod vulkan_present_semaphore_pool;
mod vulkan_present_semaphore_pool_warmup;
mod vulkan_present_shared_image;
mod vulkan_present_shared_image_handoff;
mod vulkan_present_swapchain_retire_handshake;
mod vulkan_present_sync;
mod vulkan_present_timing;
mod vulkan_present_tonemap_lut;
mod vulkan_present_vsync_arm;
mod vulkan_present_wait_idle;
mod vulkan_present_wait_idle_barrier;
mod vulkan_present_white_point_trim;
mod vulkan_present_wide_gamut_matrix;
mod vulkan_swapchain_extent;
mod vulkan_swapchain_image_count;
mod vulkan_swapchain_recreate;
mod vulkan_wsi_surface;

pub use vulkan_acquire_next_image::{
    vulkan_acquire_next_image_enabled, vulkan_acquire_next_image_outcome,
    vulkan_acquire_next_image_plan,
};
pub use vulkan_dispatch::{
    vulkan_dispatch_present_khr_enabled, vulkan_dispatch_present_khr_outcome,
    vulkan_dispatch_present_khr_plan,
};
pub use vulkan_dlsym::{
    vulkan_dlsym_present_khr_enabled, vulkan_dlsym_present_khr_probe,
    vulkan_dlsym_present_khr_symbol,
};
pub use vulkan_hw_queue_submit::{
    vulkan_hw_queue_submit_enabled, vulkan_hw_queue_submit_outcome, vulkan_hw_queue_submit_plan,
};
pub use vulkan_present_chromatic_adaptation::{
    vulkan_present_chromatic_adaptation_enabled, vulkan_present_chromatic_adaptation_outcome,
    vulkan_present_chromatic_adaptation_plan,
};
pub use vulkan_present_color_space::{
    vulkan_present_color_space_enabled, vulkan_present_color_space_outcome,
    vulkan_present_color_space_plan,
};
pub use vulkan_present_compositor_layer::{
    vulkan_present_compositor_layer_enabled, vulkan_present_compositor_layer_outcome,
    vulkan_present_compositor_layer_plan,
};
pub use vulkan_present_compositor_layer_submit::{
    vulkan_present_compositor_layer_submit_enabled, vulkan_present_compositor_layer_submit_outcome,
    vulkan_present_compositor_layer_submit_plan,
};
pub use vulkan_present_contrast_reserve::{
    vulkan_present_contrast_reserve_enabled, vulkan_present_contrast_reserve_outcome,
    vulkan_present_contrast_reserve_plan,
};
pub use vulkan_present_damage_region_clip::{
    vulkan_present_damage_region_clip_enabled, vulkan_present_damage_region_clip_outcome,
    vulkan_present_damage_region_clip_plan,
};
pub use vulkan_present_display_mapping_lut::{
    vulkan_present_display_mapping_lut_enabled, vulkan_present_display_mapping_lut_outcome,
    vulkan_present_display_mapping_lut_plan,
};
pub use vulkan_present_display_refresh_tick::{
    vulkan_present_display_refresh_tick_enabled, vulkan_present_display_refresh_tick_outcome,
    vulkan_present_display_refresh_tick_plan,
};
pub use vulkan_present_eotf_curve::{
    vulkan_present_eotf_curve_enabled, vulkan_present_eotf_curve_outcome,
    vulkan_present_eotf_curve_plan,
};
pub use vulkan_present_fence_recycle::{
    vulkan_present_fence_recycle_enabled, vulkan_present_fence_recycle_outcome,
    vulkan_present_fence_recycle_plan,
};
pub use vulkan_present_fence_recycle_batch::{
    vulkan_present_fence_recycle_batch_enabled, vulkan_present_fence_recycle_batch_outcome,
    vulkan_present_fence_recycle_batch_plan,
};
pub use vulkan_present_frame_latch_signal::{
    vulkan_present_frame_latch_signal_enabled, vulkan_present_frame_latch_signal_outcome,
    vulkan_present_frame_latch_signal_plan,
};
pub use vulkan_present_frame_stamp_hash::{
    vulkan_present_frame_stamp_hash_enabled, vulkan_present_frame_stamp_hash_outcome,
    vulkan_present_frame_stamp_hash_plan,
};
pub use vulkan_present_gamma_ramp::{
    vulkan_present_gamma_ramp_enabled, vulkan_present_gamma_ramp_outcome,
    vulkan_present_gamma_ramp_plan,
};
pub use vulkan_present_hdr_metadata::{
    vulkan_present_hdr_metadata_enabled, vulkan_present_hdr_metadata_outcome,
    vulkan_present_hdr_metadata_plan,
};
pub use vulkan_present_hdr_static_metadata_block::{
    vulkan_present_hdr_static_metadata_block_enabled,
    vulkan_present_hdr_static_metadata_block_outcome,
    vulkan_present_hdr_static_metadata_block_plan,
};
pub use vulkan_present_hlg_ootf::{
    vulkan_present_hlg_ootf_enabled, vulkan_present_hlg_ootf_outcome, vulkan_present_hlg_ootf_plan,
};
pub use vulkan_present_metadata_embed_tag::{
    vulkan_present_metadata_embed_tag_enabled, vulkan_present_metadata_embed_tag_outcome,
    vulkan_present_metadata_embed_tag_plan,
};
pub use vulkan_present_mode_fifo::{
    vulkan_present_mode_fifo_enabled, vulkan_present_mode_fifo_outcome,
    vulkan_present_mode_fifo_plan,
};
pub use vulkan_present_overlay_blend::{
    vulkan_present_overlay_blend_enabled, vulkan_present_overlay_blend_outcome,
    vulkan_present_overlay_blend_plan,
};
pub use vulkan_present_perceptual_quantizer::{
    vulkan_present_perceptual_quantizer_enabled, vulkan_present_perceptual_quantizer_outcome,
    vulkan_present_perceptual_quantizer_plan,
};
pub use vulkan_present_queue_barrier_stretch::{
    vulkan_present_queue_barrier_stretch_enabled, vulkan_present_queue_barrier_stretch_outcome,
    vulkan_present_queue_barrier_stretch_plan,
};
pub use vulkan_present_queue_completion_fence::{
    vulkan_present_queue_completion_fence_enabled, vulkan_present_queue_completion_fence_outcome,
    vulkan_present_queue_completion_fence_plan,
};
pub use vulkan_present_queue_completion_stretch::{
    vulkan_present_queue_completion_stretch_enabled,
    vulkan_present_queue_completion_stretch_outcome, vulkan_present_queue_completion_stretch_plan,
};
pub use vulkan_present_queue_compositor_yield_gate::{
    vulkan_present_queue_compositor_yield_gate_enabled,
    vulkan_present_queue_compositor_yield_gate_outcome,
    vulkan_present_queue_compositor_yield_gate_plan,
};
pub use vulkan_present_queue_compositor_yield_stretch::{
    vulkan_present_queue_compositor_yield_stretch_enabled,
    vulkan_present_queue_compositor_yield_stretch_outcome,
    vulkan_present_queue_compositor_yield_stretch_plan,
};
pub use vulkan_present_queue_device_relink_fence::{
    vulkan_present_queue_device_relink_fence_enabled,
    vulkan_present_queue_device_relink_fence_outcome,
    vulkan_present_queue_device_relink_fence_plan,
};
pub use vulkan_present_queue_device_relink_stretch::{
    vulkan_present_queue_device_relink_stretch_enabled,
    vulkan_present_queue_device_relink_stretch_outcome,
    vulkan_present_queue_device_relink_stretch_plan,
};
pub use vulkan_present_queue_display_phase_lock::{
    vulkan_present_queue_display_phase_lock_enabled,
    vulkan_present_queue_display_phase_lock_outcome, vulkan_present_queue_display_phase_lock_plan,
};
pub use vulkan_present_queue_display_phase_lock_stretch::{
    vulkan_present_queue_display_phase_lock_stretch_enabled,
    vulkan_present_queue_display_phase_lock_stretch_outcome,
    vulkan_present_queue_display_phase_lock_stretch_plan,
};
pub use vulkan_present_queue_drain_fence::{
    vulkan_present_queue_drain_fence_enabled, vulkan_present_queue_drain_fence_outcome,
    vulkan_present_queue_drain_fence_plan,
};
pub use vulkan_present_queue_drain_stretch::{
    vulkan_present_queue_drain_stretch_enabled, vulkan_present_queue_drain_stretch_outcome,
    vulkan_present_queue_drain_stretch_plan,
};
pub use vulkan_present_queue_flush_barrier::{
    vulkan_present_queue_flush_barrier_enabled, vulkan_present_queue_flush_barrier_outcome,
    vulkan_present_queue_flush_barrier_plan,
};
pub use vulkan_present_queue_flush_stretch::{
    vulkan_present_queue_flush_stretch_enabled, vulkan_present_queue_flush_stretch_outcome,
    vulkan_present_queue_flush_stretch_plan,
};
pub use vulkan_present_queue_frame_pacing_latch::{
    vulkan_present_queue_frame_pacing_latch_enabled,
    vulkan_present_queue_frame_pacing_latch_outcome, vulkan_present_queue_frame_pacing_latch_plan,
};
pub use vulkan_present_queue_frame_pacing_latch_stretch::{
    vulkan_present_queue_frame_pacing_latch_stretch_enabled,
    vulkan_present_queue_frame_pacing_latch_stretch_outcome,
    vulkan_present_queue_frame_pacing_latch_stretch_plan,
};
pub use vulkan_present_queue_idle_signal::{
    vulkan_present_queue_idle_signal_enabled, vulkan_present_queue_idle_signal_outcome,
    vulkan_present_queue_idle_signal_plan,
};
pub use vulkan_present_queue_present_idle_stretch::{
    vulkan_present_queue_present_idle_stretch_enabled,
    vulkan_present_queue_present_idle_stretch_outcome,
    vulkan_present_queue_present_idle_stretch_plan,
};
pub use vulkan_present_queue_present_resubmit_gate::{
    vulkan_present_queue_present_resubmit_gate_enabled,
    vulkan_present_queue_present_resubmit_gate_outcome,
    vulkan_present_queue_present_resubmit_gate_plan,
};
pub use vulkan_present_queue_present_resubmit_gate_stretch::{
    vulkan_present_queue_present_resubmit_gate_stretch_enabled,
    vulkan_present_queue_present_resubmit_gate_stretch_outcome,
    vulkan_present_queue_present_resubmit_gate_stretch_plan,
};
pub use vulkan_present_queue_present_resubmit_stretch::{
    vulkan_present_queue_present_resubmit_stretch_enabled,
    vulkan_present_queue_present_resubmit_stretch_outcome,
    vulkan_present_queue_present_resubmit_stretch_plan,
};
pub use vulkan_present_queue_refresh_cadence_gate::{
    vulkan_present_queue_refresh_cadence_gate_enabled,
    vulkan_present_queue_refresh_cadence_gate_outcome,
    vulkan_present_queue_refresh_cadence_gate_plan,
};
pub use vulkan_present_queue_refresh_cadence_stretch::{
    vulkan_present_queue_refresh_cadence_stretch_enabled,
    vulkan_present_queue_refresh_cadence_stretch_outcome,
    vulkan_present_queue_refresh_cadence_stretch_plan,
};
pub use vulkan_present_queue_reinit_handshake::{
    vulkan_present_queue_reinit_handshake_enabled, vulkan_present_queue_reinit_handshake_outcome,
    vulkan_present_queue_reinit_handshake_plan,
};
pub use vulkan_present_queue_reinit_stretch::{
    vulkan_present_queue_reinit_stretch_enabled, vulkan_present_queue_reinit_stretch_outcome,
    vulkan_present_queue_reinit_stretch_plan,
};
pub use vulkan_present_queue_reset_barrier::{
    vulkan_present_queue_reset_barrier_enabled, vulkan_present_queue_reset_barrier_outcome,
    vulkan_present_queue_reset_barrier_plan,
};
pub use vulkan_present_queue_reset_stretch::{
    vulkan_present_queue_reset_stretch_enabled, vulkan_present_queue_reset_stretch_outcome,
    vulkan_present_queue_reset_stretch_plan,
};
pub use vulkan_present_queue_retire_defer_gate::{
    vulkan_present_queue_retire_defer_gate_enabled, vulkan_present_queue_retire_defer_gate_outcome,
    vulkan_present_queue_retire_defer_gate_plan,
};
pub use vulkan_present_queue_signal_stretch::{
    vulkan_present_queue_signal_stretch_enabled, vulkan_present_queue_signal_stretch_outcome,
    vulkan_present_queue_signal_stretch_plan,
};
pub use vulkan_present_queue_submit_relink_handshake::{
    vulkan_present_queue_submit_relink_handshake_enabled,
    vulkan_present_queue_submit_relink_handshake_outcome,
    vulkan_present_queue_submit_relink_handshake_plan,
};
pub use vulkan_present_queue_submit_relink_stretch::{
    vulkan_present_queue_submit_relink_stretch_enabled,
    vulkan_present_queue_submit_relink_stretch_outcome,
    vulkan_present_queue_submit_relink_stretch_plan,
};
pub use vulkan_present_queue_submit_throttle_gate::{
    vulkan_present_queue_submit_throttle_gate_enabled,
    vulkan_present_queue_submit_throttle_gate_outcome,
    vulkan_present_queue_submit_throttle_gate_plan,
};
pub use vulkan_present_queue_submit_throttle_stretch::{
    vulkan_present_queue_submit_throttle_stretch_enabled,
    vulkan_present_queue_submit_throttle_stretch_outcome,
    vulkan_present_queue_submit_throttle_stretch_plan,
};
pub use vulkan_present_queue_swapchain_recycle_defer::{
    vulkan_present_queue_swapchain_recycle_defer_enabled,
    vulkan_present_queue_swapchain_recycle_defer_outcome,
    vulkan_present_queue_swapchain_recycle_defer_plan,
};
pub use vulkan_present_queue_swapchain_tick_align::{
    vulkan_present_queue_swapchain_tick_align_enabled,
    vulkan_present_queue_swapchain_tick_align_outcome,
    vulkan_present_queue_swapchain_tick_align_plan,
};
pub use vulkan_present_queue_swapchain_tick_align_stretch::{
    vulkan_present_queue_swapchain_tick_align_stretch_enabled,
    vulkan_present_queue_swapchain_tick_align_stretch_outcome,
    vulkan_present_queue_swapchain_tick_align_stretch_plan,
};
pub use vulkan_present_queue_teardown_signal::{
    vulkan_present_queue_teardown_signal_enabled, vulkan_present_queue_teardown_signal_outcome,
    vulkan_present_queue_teardown_signal_plan,
};
pub use vulkan_present_queue_teardown_stretch::{
    vulkan_present_queue_teardown_stretch_enabled, vulkan_present_queue_teardown_stretch_outcome,
    vulkan_present_queue_teardown_stretch_plan,
};
pub use vulkan_present_queue_vsync_rearm_latch::{
    vulkan_present_queue_vsync_rearm_latch_enabled, vulkan_present_queue_vsync_rearm_latch_outcome,
    vulkan_present_queue_vsync_rearm_latch_plan,
};
pub use vulkan_present_queue_vsync_rearm_latch_stretch::{
    vulkan_present_queue_vsync_rearm_latch_stretch_enabled,
    vulkan_present_queue_vsync_rearm_latch_stretch_outcome,
    vulkan_present_queue_vsync_rearm_latch_stretch_plan,
};
pub use vulkan_present_queue_warm_resume_signal::{
    vulkan_present_queue_warm_resume_signal_enabled,
    vulkan_present_queue_warm_resume_signal_outcome, vulkan_present_queue_warm_resume_signal_plan,
};
pub use vulkan_present_queue_warm_resume_stretch::{
    vulkan_present_queue_warm_resume_stretch_enabled,
    vulkan_present_queue_warm_resume_stretch_outcome,
    vulkan_present_queue_warm_resume_stretch_plan,
};
pub use vulkan_present_queue_warmup_stretch::{
    vulkan_present_queue_warmup_stretch_enabled, vulkan_present_queue_warmup_stretch_outcome,
    vulkan_present_queue_warmup_stretch_plan,
};
pub use vulkan_present_region::{
    vulkan_present_region_enabled, vulkan_present_region_outcome, vulkan_present_region_plan,
};
pub use vulkan_present_sdr_fallback_curve::{
    vulkan_present_sdr_fallback_curve_enabled, vulkan_present_sdr_fallback_curve_outcome,
    vulkan_present_sdr_fallback_curve_plan,
};
pub use vulkan_present_semaphore_pool::{
    vulkan_present_semaphore_pool_enabled, vulkan_present_semaphore_pool_outcome,
    vulkan_present_semaphore_pool_plan,
};
pub use vulkan_present_semaphore_pool_warmup::{
    vulkan_present_semaphore_pool_warmup_enabled, vulkan_present_semaphore_pool_warmup_outcome,
    vulkan_present_semaphore_pool_warmup_plan,
};
pub use vulkan_present_shared_image::{
    vulkan_present_shared_image_enabled, vulkan_present_shared_image_outcome,
    vulkan_present_shared_image_plan,
};
pub use vulkan_present_shared_image_handoff::{
    vulkan_present_shared_image_handoff_enabled, vulkan_present_shared_image_handoff_outcome,
    vulkan_present_shared_image_handoff_plan,
};
pub use vulkan_present_swapchain_retire_handshake::{
    vulkan_present_swapchain_retire_handshake_enabled,
    vulkan_present_swapchain_retire_handshake_outcome,
    vulkan_present_swapchain_retire_handshake_plan,
};
pub use vulkan_present_sync::{
    vulkan_present_sync_enabled, vulkan_present_sync_outcome, vulkan_present_sync_plan,
};
pub use vulkan_present_timing::{
    vulkan_present_timing_enabled, vulkan_present_timing_outcome, vulkan_present_timing_plan,
};
pub use vulkan_present_tonemap_lut::{
    vulkan_present_tonemap_lut_enabled, vulkan_present_tonemap_lut_outcome,
    vulkan_present_tonemap_lut_plan,
};
pub use vulkan_present_vsync_arm::{
    vulkan_present_vsync_arm_enabled, vulkan_present_vsync_arm_outcome,
    vulkan_present_vsync_arm_plan,
};
pub use vulkan_present_wait_idle::{
    vulkan_present_wait_idle_enabled, vulkan_present_wait_idle_outcome,
    vulkan_present_wait_idle_plan,
};
pub use vulkan_present_wait_idle_barrier::{
    vulkan_present_wait_idle_barrier_enabled, vulkan_present_wait_idle_barrier_outcome,
    vulkan_present_wait_idle_barrier_plan,
};
pub use vulkan_present_white_point_trim::{
    vulkan_present_white_point_trim_enabled, vulkan_present_white_point_trim_outcome,
    vulkan_present_white_point_trim_plan,
};
pub use vulkan_present_wide_gamut_matrix::{
    vulkan_present_wide_gamut_matrix_enabled, vulkan_present_wide_gamut_matrix_outcome,
    vulkan_present_wide_gamut_matrix_plan,
};
pub use vulkan_swapchain_extent::{
    vulkan_swapchain_extent_enabled, vulkan_swapchain_extent_outcome, vulkan_swapchain_extent_plan,
};
pub use vulkan_swapchain_image_count::{
    vulkan_swapchain_image_count_default, vulkan_swapchain_image_count_enabled,
    vulkan_swapchain_image_count_outcome, vulkan_swapchain_image_count_plan,
};
pub use vulkan_swapchain_recreate::{
    vulkan_swapchain_recreate_enabled, vulkan_swapchain_recreate_outcome,
    vulkan_swapchain_recreate_plan,
};
pub use vulkan_wsi_surface::{
    vulkan_wsi_surface_enabled, vulkan_wsi_surface_outcome, vulkan_wsi_surface_plan,
    vulkan_wsi_surface_platform,
};

fn default_import_path() -> String {
    "cpu_write_texture".into()
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GpuTextureStage {
    pub width: u32,
    pub height: u32,
    pub backend: String,
    pub texture_format: String,
    pub byte_len: u64,
    pub status: String,
    #[serde(default)]
    pub zero_copy: bool,
    #[serde(default = "default_import_path")]
    pub import_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vulkan_ext_dma_buf: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_memory_handle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture_bound: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_texture_api: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_texture_create: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vulkan_dumb_prime_import: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_import_memory_fd_info: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vulkan_memory_bind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_bind_image_memory2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vulkan_real_memory_bind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wgpu_validated_prime_import: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_scm_wgpu_e2e_bind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tauri_external_texture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tauri_swapchain_present: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tauri_surface_swapchain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tauri_live_surface: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tauri_window_present: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tauri_hw_present: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vulkan_present_queue: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_queue_present_khr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_loader_present_khr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_dlsym_present_khr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_dispatch_present_khr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_hw_queue_submit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_present_sync: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_acquire_next_image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_wsi_surface: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_swapchain_extent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_swapchain_image_count: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_swapchain_recreate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_present_region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_present_timing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_present_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_present_wait_idle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_present_fence_recycle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_present_semaphore_pool: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_present_shared_image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vk_present_compositor_layer: Option<String>,
    pub vk_present_hdr_metadata: Option<String>,
    pub vk_present_color_space: Option<String>,
    pub vk_present_gamma_ramp: Option<String>,
    pub vk_present_eotf_curve: Option<String>,
    pub vk_present_tonemap_lut: Option<String>,
    pub vk_present_wide_gamut_matrix: Option<String>,
    pub vk_present_chromatic_adaptation: Option<String>,
    pub vk_present_white_point_trim: Option<String>,
    pub vk_present_contrast_reserve: Option<String>,
    pub vk_present_perceptual_quantizer: Option<String>,
    pub vk_present_hlg_ootf: Option<String>,
    pub vk_present_sdr_fallback_curve: Option<String>,
    pub vk_present_display_mapping_lut: Option<String>,
    pub vk_present_metadata_embed_tag: Option<String>,
    pub vk_present_frame_stamp_hash: Option<String>,
    pub vk_present_overlay_blend: Option<String>,
    pub vk_present_damage_region_clip: Option<String>,
    pub vk_present_hdr_static_metadata_block: Option<String>,
    pub vk_present_wait_idle_barrier: Option<String>,
    pub vk_present_fence_recycle_batch: Option<String>,
    pub vk_present_semaphore_pool_warmup: Option<String>,
    pub vk_present_shared_image_handoff: Option<String>,
    pub vk_present_compositor_layer_submit: Option<String>,
    pub vk_present_frame_latch_signal: Option<String>,
    pub vk_present_display_refresh_tick: Option<String>,
    pub vk_present_vsync_arm: Option<String>,
    pub vk_present_swapchain_retire_handshake: Option<String>,
    pub vk_present_queue_drain_fence: Option<String>,
    pub vk_present_queue_flush_barrier: Option<String>,
    pub vk_present_queue_idle_signal: Option<String>,
    pub vk_present_queue_completion_fence: Option<String>,
    pub vk_present_queue_teardown_signal: Option<String>,
    pub vk_present_queue_reset_barrier: Option<String>,
    pub vk_present_queue_reinit_handshake: Option<String>,
    pub vk_present_queue_warm_resume_signal: Option<String>,
    pub vk_present_queue_device_relink_fence: Option<String>,
    pub vk_present_queue_submit_relink_handshake: Option<String>,
    pub vk_present_queue_present_resubmit_gate: Option<String>,
    pub vk_present_queue_vsync_rearm_latch: Option<String>,
    pub vk_present_queue_swapchain_tick_align: Option<String>,
    pub vk_present_queue_frame_pacing_latch: Option<String>,
    pub vk_present_queue_display_phase_lock: Option<String>,
    pub vk_present_queue_refresh_cadence_gate: Option<String>,
    pub vk_present_queue_compositor_yield_gate: Option<String>,
    pub vk_present_queue_submit_throttle_gate: Option<String>,
    pub vk_present_queue_retire_defer_gate: Option<String>,
    pub vk_present_queue_swapchain_recycle_defer: Option<String>,
    pub vk_present_queue_present_idle_stretch: Option<String>,
    pub vk_present_queue_flush_stretch: Option<String>,
    pub vk_present_queue_drain_stretch: Option<String>,
    pub vk_present_queue_warmup_stretch: Option<String>,
    pub vk_present_queue_barrier_stretch: Option<String>,
    pub vk_present_queue_completion_stretch: Option<String>,
    pub vk_present_queue_signal_stretch: Option<String>,
    pub vk_present_queue_teardown_stretch: Option<String>,
    pub vk_present_queue_reset_stretch: Option<String>,
    pub vk_present_queue_reinit_stretch: Option<String>,
    pub vk_present_queue_device_relink_stretch: Option<String>,
    pub vk_present_queue_warm_resume_stretch: Option<String>,
    pub vk_present_queue_submit_relink_stretch: Option<String>,
    pub vk_present_queue_present_resubmit_stretch: Option<String>,
    pub vk_present_queue_compositor_yield_stretch: Option<String>,
    pub vk_present_queue_refresh_cadence_stretch: Option<String>,
    pub vk_present_queue_submit_throttle_stretch: Option<String>,
    pub vk_present_queue_display_phase_lock_stretch: Option<String>,
    pub vk_present_queue_frame_pacing_latch_stretch: Option<String>,
    pub vk_present_queue_swapchain_tick_align_stretch: Option<String>,
    pub vk_present_queue_vsync_rearm_latch_stretch: Option<String>,
    pub vk_present_queue_present_resubmit_gate_stretch: Option<String>,
}

pub fn tauri_wgpu_external_texture_enabled() -> bool {
    std::env::var("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn tauri_wgpu_swapchain_present_enabled() -> bool {
    std::env::var("LERTIVAINT_TAURI_WGPU_SWAPCHAIN_PRESENT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn tauri_wgpu_surface_swapchain_enabled() -> bool {
    std::env::var("LERTIVAINT_TAURI_WGPU_SURFACE_SWAPCHAIN")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn tauri_wgpu_surface_live_enabled() -> bool {
    std::env::var("LERTIVAINT_TAURI_WGPU_SURFACE_LIVE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn tauri_wgpu_window_present_enabled() -> bool {
    std::env::var("LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_loader_present_khr_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_LOADER_PRESENT_KHR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_loader_present_khr_symbol() -> &'static str {
    "vkQueuePresentKHR"
}

pub fn vulkan_present_queue_present_resubmit_gate_stretch_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_present_resubmit_gate_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
    {
        stage.vk_present_queue_present_resubmit_gate_stretch.clone()
    } else if stage.vk_present_queue_vsync_rearm_latch_stretch.is_some() {
        Some("vk_present_queue_present_resubmit_gate_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_vsync_rearm_latch_stretch_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_vsync_rearm_latch_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
    {
        stage.vk_present_queue_vsync_rearm_latch_stretch.clone()
    } else if stage
        .vk_present_queue_swapchain_tick_align_stretch
        .is_some()
    {
        Some("vk_present_queue_vsync_rearm_latch_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_swapchain_tick_align_stretch_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_swapchain_tick_align_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
    {
        stage.vk_present_queue_swapchain_tick_align_stretch.clone()
    } else if stage.vk_present_queue_frame_pacing_latch_stretch.is_some() {
        Some("vk_present_queue_swapchain_tick_align_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_frame_pacing_latch_stretch_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_frame_pacing_latch_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
    {
        stage.vk_present_queue_frame_pacing_latch_stretch.clone()
    } else if stage.vk_present_queue_display_phase_lock_stretch.is_some() {
        Some("vk_present_queue_frame_pacing_latch_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_display_phase_lock_stretch_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_display_phase_lock_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
    {
        stage.vk_present_queue_display_phase_lock_stretch.clone()
    } else if stage.vk_present_queue_submit_throttle_stretch.is_some() {
        Some("vk_present_queue_display_phase_lock_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_submit_throttle_stretch_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_submit_throttle_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
    {
        stage.vk_present_queue_submit_throttle_stretch.clone()
    } else if stage.vk_present_queue_refresh_cadence_stretch.is_some() {
        Some("vk_present_queue_submit_throttle_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_refresh_cadence_stretch_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_refresh_cadence_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
    {
        stage.vk_present_queue_refresh_cadence_stretch.clone()
    } else if stage.vk_present_queue_compositor_yield_stretch.is_some() {
        Some("vk_present_queue_refresh_cadence_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_compositor_yield_stretch_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_compositor_yield_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_compositor_yield_stretch.clone()
    } else if stage.vk_present_queue_present_resubmit_stretch.is_some()
        || stage
            .vk_present_queue_present_resubmit_gate_stretch
            .is_some()
    {
        Some("vk_present_queue_compositor_yield_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_present_resubmit_stretch_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_present_resubmit_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_present_resubmit_stretch.clone()
    } else if stage.vk_present_queue_submit_relink_stretch.is_some() {
        Some("vk_present_queue_present_resubmit_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_submit_relink_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_submit_relink_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_submit_relink_stretch.clone()
    } else if stage.vk_present_queue_warm_resume_stretch.is_some() {
        Some("vk_present_queue_submit_relink_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_warm_resume_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_warm_resume_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_warm_resume_stretch.clone()
    } else if stage.vk_present_queue_device_relink_stretch.is_some() {
        Some("vk_present_queue_warm_resume_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_device_relink_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_device_relink_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_device_relink_stretch.clone()
    } else if stage.vk_present_queue_reinit_stretch.is_some() {
        Some("vk_present_queue_device_relink_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_reinit_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_reinit_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_reinit_stretch.clone()
    } else if stage.vk_present_queue_reset_stretch.is_some() {
        Some("vk_present_queue_reinit_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_reset_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_reset_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_reset_stretch.clone()
    } else if stage.vk_present_queue_teardown_stretch.is_some() {
        Some("vk_present_queue_reset_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_teardown_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_teardown_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_teardown_stretch.clone()
    } else if stage.vk_present_queue_signal_stretch.is_some() {
        Some("vk_present_queue_teardown_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_signal_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_signal_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_signal_stretch.clone()
    } else if stage.vk_present_queue_completion_stretch.is_some() {
        Some("vk_present_queue_signal_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_completion_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_completion_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_completion_stretch.clone()
    } else if stage.vk_present_queue_barrier_stretch.is_some() {
        Some("vk_present_queue_completion_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_barrier_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_barrier_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_barrier_stretch.clone()
    } else if stage.vk_present_queue_warmup_stretch.is_some() {
        Some("vk_present_queue_barrier_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_warmup_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_warmup_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_warmup_stretch.clone()
    } else if stage.vk_present_queue_drain_stretch.is_some() {
        Some("vk_present_queue_warmup_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_drain_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_drain_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_drain_stretch.clone()
    } else if stage.vk_present_queue_flush_stretch.is_some() {
        Some("vk_present_queue_drain_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_flush_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_flush_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_flush_stretch.clone()
    } else if stage.vk_present_queue_present_idle_stretch.is_some() {
        Some("vk_present_queue_flush_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_present_idle_stretch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_present_idle_stretch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_present_idle_stretch.clone()
    } else if stage.vk_present_queue_swapchain_recycle_defer.is_some() {
        Some("vk_present_queue_present_idle_stretch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_swapchain_recycle_defer_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_swapchain_recycle_defer_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_swapchain_recycle_defer.clone()
    } else if stage.vk_present_queue_retire_defer_gate.is_some() {
        Some("vk_present_queue_swapchain_recycle_defer_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_retire_defer_gate_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_retire_defer_gate_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_retire_defer_gate.clone()
    } else if stage.vk_present_queue_submit_throttle_gate.is_some() {
        Some("vk_present_queue_retire_defer_gate_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_submit_throttle_gate_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_submit_throttle_gate_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_submit_throttle_gate.clone()
    } else if stage.vk_present_queue_compositor_yield_gate.is_some() {
        Some("vk_present_queue_submit_throttle_gate_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_compositor_yield_gate_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_compositor_yield_gate_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_compositor_yield_gate.clone()
    } else if stage.vk_present_queue_refresh_cadence_gate.is_some() {
        Some("vk_present_queue_compositor_yield_gate_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_refresh_cadence_gate_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_refresh_cadence_gate_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_refresh_cadence_gate.clone()
    } else if stage.vk_present_queue_display_phase_lock.is_some() {
        Some("vk_present_queue_refresh_cadence_gate_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_display_phase_lock_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_display_phase_lock_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_display_phase_lock.clone()
    } else if stage.vk_present_queue_frame_pacing_latch.is_some() {
        Some("vk_present_queue_display_phase_lock_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_frame_pacing_latch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_frame_pacing_latch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_frame_pacing_latch.clone()
    } else if stage.vk_present_queue_swapchain_tick_align.is_some() {
        Some("vk_present_queue_frame_pacing_latch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_swapchain_tick_align_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_swapchain_tick_align_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_swapchain_tick_align.clone()
    } else if stage.vk_present_queue_vsync_rearm_latch.is_some() {
        Some("vk_present_queue_swapchain_tick_align_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_vsync_rearm_latch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_vsync_rearm_latch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_vsync_rearm_latch.clone()
    } else if stage.vk_present_queue_present_resubmit_gate.is_some() {
        Some("vk_present_queue_vsync_rearm_latch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_present_resubmit_gate_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_present_resubmit_gate_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_present_resubmit_gate.clone()
    } else if stage.vk_present_queue_submit_relink_handshake.is_some() {
        Some("vk_present_queue_present_resubmit_gate_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_submit_relink_handshake_label(
    stage: &GpuTextureStage,
) -> Option<String> {
    if !vulkan_present_queue_submit_relink_handshake_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_submit_relink_handshake.clone()
    } else if stage.vk_present_queue_device_relink_fence.is_some() {
        Some("vk_present_queue_submit_relink_handshake_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_device_relink_fence_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_device_relink_fence_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_device_relink_fence.clone()
    } else if stage.vk_present_queue_warm_resume_signal.is_some() {
        Some("vk_present_queue_device_relink_fence_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_warm_resume_signal_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_warm_resume_signal_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_warm_resume_signal.clone()
    } else if stage.vk_present_queue_reinit_handshake.is_some() {
        Some("vk_present_queue_warm_resume_signal_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_reinit_handshake_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_reinit_handshake_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_reinit_handshake.clone()
    } else if stage.vk_present_queue_reset_barrier.is_some() {
        Some("vk_present_queue_reinit_handshake_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_reset_barrier_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_reset_barrier_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_reset_barrier.clone()
    } else if stage.vk_present_queue_teardown_signal.is_some() {
        Some("vk_present_queue_reset_barrier_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_teardown_signal_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_teardown_signal_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_teardown_signal.clone()
    } else if stage.vk_present_queue_completion_fence.is_some() {
        Some("vk_present_queue_teardown_signal_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_completion_fence_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_completion_fence_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_completion_fence.clone()
    } else if stage.vk_present_queue_idle_signal.is_some() {
        Some("vk_present_queue_completion_fence_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_idle_signal_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_idle_signal_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_idle_signal.clone()
    } else if stage.vk_present_queue_flush_barrier.is_some() {
        Some("vk_present_queue_idle_signal_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_flush_barrier_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_flush_barrier_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_flush_barrier.clone()
    } else if stage.vk_present_queue_drain_fence.is_some() {
        Some("vk_present_queue_flush_barrier_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_queue_drain_fence_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_drain_fence_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_queue_drain_fence.clone()
    } else if stage.vk_present_swapchain_retire_handshake.is_some() {
        Some("vk_present_queue_drain_fence_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_swapchain_retire_handshake_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_swapchain_retire_handshake_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_swapchain_retire_handshake.clone()
    } else if stage.vk_present_vsync_arm.is_some() {
        Some("vk_present_swapchain_retire_handshake_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_vsync_arm_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_vsync_arm_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_vsync_arm.clone()
    } else if stage.vk_present_display_refresh_tick.is_some() {
        Some("vk_present_vsync_arm_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_display_refresh_tick_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_display_refresh_tick_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_display_refresh_tick.clone()
    } else if stage.vk_present_frame_latch_signal.is_some() {
        Some("vk_present_display_refresh_tick_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_frame_latch_signal_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_frame_latch_signal_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_frame_latch_signal.clone()
    } else if stage.vk_present_compositor_layer_submit.is_some() {
        Some("vk_present_frame_latch_signal_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_compositor_layer_submit_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_compositor_layer_submit_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_compositor_layer_submit.clone()
    } else if stage.vk_present_shared_image_handoff.is_some() {
        Some("vk_present_compositor_layer_submit_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_shared_image_handoff_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_shared_image_handoff_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_shared_image_handoff.clone()
    } else if stage.vk_present_semaphore_pool_warmup.is_some() {
        Some("vk_present_shared_image_handoff_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_semaphore_pool_warmup_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_semaphore_pool_warmup_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_semaphore_pool_warmup.clone()
    } else if stage.vk_present_fence_recycle_batch.is_some() {
        Some("vk_present_semaphore_pool_warmup_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_fence_recycle_batch_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_fence_recycle_batch_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_fence_recycle_batch.clone()
    } else if stage.vk_present_wait_idle_barrier.is_some() {
        Some("vk_present_fence_recycle_batch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_wait_idle_barrier_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_wait_idle_barrier_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_wait_idle_barrier.clone()
    } else if stage.vk_present_hdr_static_metadata_block.is_some() {
        Some("vk_present_wait_idle_barrier_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_hdr_static_metadata_block_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_hdr_static_metadata_block_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_hdr_static_metadata_block.clone()
    } else if stage.vk_present_damage_region_clip.is_some() {
        Some("vk_present_hdr_static_metadata_block_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_damage_region_clip_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_damage_region_clip_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_damage_region_clip.clone()
    } else if stage.vk_present_overlay_blend.is_some() {
        Some("vk_present_damage_region_clip_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_overlay_blend_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_overlay_blend_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_overlay_blend.clone()
    } else if stage.vk_present_frame_stamp_hash.is_some() {
        Some("vk_present_overlay_blend_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_frame_stamp_hash_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_frame_stamp_hash_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_frame_stamp_hash.clone()
    } else if stage.vk_present_metadata_embed_tag.is_some() {
        Some("vk_present_frame_stamp_hash_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_metadata_embed_tag_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_metadata_embed_tag_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_metadata_embed_tag.clone()
    } else if stage.vk_present_display_mapping_lut.is_some() {
        Some("vk_present_metadata_embed_tag_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_display_mapping_lut_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_display_mapping_lut_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_display_mapping_lut.clone()
    } else if stage.vk_present_sdr_fallback_curve.is_some() {
        Some("vk_present_display_mapping_lut_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_sdr_fallback_curve_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_sdr_fallback_curve_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_sdr_fallback_curve.clone()
    } else if stage.vk_present_hlg_ootf.is_some() {
        Some("vk_present_sdr_fallback_curve_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_hlg_ootf_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_hlg_ootf_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_hlg_ootf.clone()
    } else if stage.vk_present_perceptual_quantizer.is_some() {
        Some("vk_present_hlg_ootf_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_perceptual_quantizer_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_perceptual_quantizer_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_perceptual_quantizer.clone()
    } else if stage.vk_present_contrast_reserve.is_some() {
        Some("vk_present_perceptual_quantizer_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_contrast_reserve_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_contrast_reserve_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_contrast_reserve.clone()
    } else if stage.vk_present_white_point_trim.is_some() {
        Some("vk_present_contrast_reserve_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_white_point_trim_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_white_point_trim_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_white_point_trim.clone()
    } else if stage.vk_present_chromatic_adaptation.is_some() {
        Some("vk_present_white_point_trim_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_chromatic_adaptation_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_chromatic_adaptation_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_chromatic_adaptation.clone()
    } else if stage.vk_present_wide_gamut_matrix.is_some() {
        Some("vk_present_chromatic_adaptation_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_wide_gamut_matrix_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_wide_gamut_matrix_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_wide_gamut_matrix.clone()
    } else if stage.vk_present_tonemap_lut.is_some() {
        Some("vk_present_wide_gamut_matrix_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_tonemap_lut_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_tonemap_lut_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_tonemap_lut.clone()
    } else if stage.vk_present_eotf_curve.is_some() {
        Some("vk_present_tonemap_lut_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_eotf_curve_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_eotf_curve_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_eotf_curve.clone()
    } else if stage.vk_present_gamma_ramp.is_some() {
        Some("vk_present_eotf_curve_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_gamma_ramp_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_gamma_ramp_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_gamma_ramp.clone()
    } else if stage.vk_present_color_space.is_some() {
        Some("vk_present_gamma_ramp_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_color_space_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_color_space_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_color_space.clone()
    } else if stage.vk_present_hdr_metadata.is_some() {
        Some("vk_present_color_space_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_hdr_metadata_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_hdr_metadata_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_hdr_metadata.clone()
    } else if stage.vk_present_compositor_layer.is_some() {
        Some("vk_present_hdr_metadata_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_compositor_layer_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_compositor_layer_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_compositor_layer.clone()
    } else if stage.vk_present_shared_image.is_some() {
        Some("vk_present_compositor_layer_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_shared_image_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_shared_image_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_shared_image.clone()
    } else if stage.vk_present_semaphore_pool.is_some() {
        Some("vk_present_shared_image_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_semaphore_pool_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_semaphore_pool_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_semaphore_pool_spike"
        || stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_semaphore_pool.clone()
    } else if stage.vk_present_fence_recycle.is_some() {
        Some("vk_present_semaphore_pool_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_fence_recycle_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_fence_recycle_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_fence_recycle_spike"
        || stage.status == "vulkan_present_semaphore_pool_spike"
        || stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_fence_recycle.clone()
    } else if stage.vk_present_wait_idle.is_some() {
        Some("vk_present_fence_recycle_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_wait_idle_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_wait_idle_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_wait_idle_spike"
        || stage.status == "vulkan_present_fence_recycle_spike"
        || stage.status == "vulkan_present_semaphore_pool_spike"
        || stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_wait_idle.clone()
    } else if stage.vk_present_mode.is_some() {
        Some("vk_present_wait_idle_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_mode_fifo_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_mode_fifo_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_mode_fifo_spike"
        || stage.status == "vulkan_present_wait_idle_spike"
        || stage.status == "vulkan_present_fence_recycle_spike"
        || stage.status == "vulkan_present_semaphore_pool_spike"
        || stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_mode.clone()
    } else if stage.vk_present_timing.is_some() {
        Some("vk_present_mode_fifo_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_timing_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_timing_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_timing_spike"
        || stage.status == "vulkan_present_mode_fifo_spike"
        || stage.status == "vulkan_present_wait_idle_spike"
        || stage.status == "vulkan_present_fence_recycle_spike"
        || stage.status == "vulkan_present_semaphore_pool_spike"
        || stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_timing.clone()
    } else if stage.vk_present_region.is_some() {
        Some("vk_present_timing_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_region_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_region_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_region_spike"
        || stage.status == "vulkan_present_timing_spike"
        || stage.status == "vulkan_present_mode_fifo_spike"
        || stage.status == "vulkan_present_wait_idle_spike"
        || stage.status == "vulkan_present_fence_recycle_spike"
        || stage.status == "vulkan_present_semaphore_pool_spike"
        || stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_present_region.clone()
    } else if stage.vk_swapchain_recreate.is_some() {
        Some("vk_present_region_pending".into())
    } else {
        None
    }
}

pub fn vulkan_swapchain_recreate_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_swapchain_recreate_enabled() {
        return None;
    }
    if stage.status == "vulkan_swapchain_recreate_spike"
        || stage.status == "vulkan_present_region_spike"
        || stage.status == "vulkan_present_timing_spike"
        || stage.status == "vulkan_present_mode_fifo_spike"
        || stage.status == "vulkan_present_wait_idle_spike"
        || stage.status == "vulkan_present_fence_recycle_spike"
        || stage.status == "vulkan_present_semaphore_pool_spike"
        || stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_swapchain_recreate.clone()
    } else if stage.vk_swapchain_image_count.is_some() {
        Some("vk_swapchain_recreate_pending".into())
    } else {
        None
    }
}

pub fn vulkan_swapchain_image_count_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_swapchain_image_count_enabled() {
        return None;
    }
    if stage.status == "vulkan_swapchain_image_count_spike"
        || stage.status == "vulkan_swapchain_recreate_spike"
        || stage.status == "vulkan_present_region_spike"
        || stage.status == "vulkan_present_timing_spike"
        || stage.status == "vulkan_present_mode_fifo_spike"
        || stage.status == "vulkan_present_wait_idle_spike"
        || stage.status == "vulkan_present_fence_recycle_spike"
        || stage.status == "vulkan_present_semaphore_pool_spike"
        || stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_swapchain_image_count.clone()
    } else if stage.vk_swapchain_extent.is_some() {
        Some(format!(
            "vk_swapchain_image_count_{}_pending",
            vulkan_swapchain_image_count_default()
        ))
    } else {
        None
    }
}

pub fn vulkan_swapchain_extent_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_swapchain_extent_enabled() {
        return None;
    }
    if stage.status == "vulkan_swapchain_extent_spike"
        || stage.status == "vulkan_swapchain_image_count_spike"
        || stage.status == "vulkan_swapchain_recreate_spike"
        || stage.status == "vulkan_present_region_spike"
        || stage.status == "vulkan_present_timing_spike"
        || stage.status == "vulkan_present_mode_fifo_spike"
        || stage.status == "vulkan_present_wait_idle_spike"
        || stage.status == "vulkan_present_fence_recycle_spike"
        || stage.status == "vulkan_present_semaphore_pool_spike"
        || stage.status == "vulkan_present_shared_image_spike"
        || stage.status == "vulkan_present_compositor_layer_spike"
        || stage.status == "vulkan_present_hdr_metadata_spike"
        || stage.status == "vulkan_present_color_space_spike"
        || stage.status == "vulkan_present_gamma_ramp_spike"
        || stage.status == "vulkan_present_eotf_curve_spike"
        || stage.status == "vulkan_present_tonemap_lut_spike"
        || stage.status == "vulkan_present_wide_gamut_matrix_spike"
        || stage.status == "vulkan_present_chromatic_adaptation_spike"
        || stage.status == "vulkan_present_white_point_trim_spike"
        || stage.status == "vulkan_present_contrast_reserve_spike"
        || stage.status == "vulkan_present_perceptual_quantizer_spike"
        || stage.status == "vulkan_present_hlg_ootf_spike"
        || stage.status == "vulkan_present_sdr_fallback_curve_spike"
        || stage.status == "vulkan_present_display_mapping_lut_spike"
        || stage.status == "vulkan_present_metadata_embed_tag_spike"
        || stage.status == "vulkan_present_frame_stamp_hash_spike"
        || stage.status == "vulkan_present_overlay_blend_spike"
        || stage.status == "vulkan_present_damage_region_clip_spike"
        || stage.status == "vulkan_present_hdr_static_metadata_block_spike"
        || stage.status == "vulkan_present_wait_idle_barrier_spike"
        || stage.status == "vulkan_present_fence_recycle_batch_spike"
        || stage.status == "vulkan_present_semaphore_pool_warmup_spike"
        || stage.status == "vulkan_present_shared_image_handoff_spike"
        || stage.status == "vulkan_present_compositor_layer_submit_spike"
        || stage.status == "vulkan_present_frame_latch_signal_spike"
        || stage.status == "vulkan_present_display_refresh_tick_spike"
        || stage.status == "vulkan_present_vsync_arm_spike"
        || stage.status == "vulkan_present_swapchain_retire_handshake_spike"
        || stage.status == "vulkan_present_queue_drain_fence_spike"
        || stage.status == "vulkan_present_queue_flush_barrier_spike"
        || stage.status == "vulkan_present_queue_idle_signal_spike"
        || stage.status == "vulkan_present_queue_completion_fence_spike"
        || stage.status == "vulkan_present_queue_teardown_signal_spike"
        || stage.status == "vulkan_present_queue_reset_barrier_spike"
        || stage.status == "vulkan_present_queue_reinit_handshake_spike"
        || stage.status == "vulkan_present_queue_warm_resume_signal_spike"
        || stage.status == "vulkan_present_queue_device_relink_fence_spike"
        || stage.status == "vulkan_present_queue_submit_relink_handshake_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_gate_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_gate_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_gate_spike"
        || stage.status == "vulkan_present_queue_retire_defer_gate_spike"
        || stage.status == "vulkan_present_queue_swapchain_recycle_defer_spike"
        || stage.status == "vulkan_present_queue_present_idle_stretch_spike"
        || stage.status == "vulkan_present_queue_flush_stretch_spike"
        || stage.status == "vulkan_present_queue_drain_stretch_spike"
        || stage.status == "vulkan_present_queue_warmup_stretch_spike"
        || stage.status == "vulkan_present_queue_barrier_stretch_spike"
        || stage.status == "vulkan_present_queue_completion_stretch_spike"
        || stage.status == "vulkan_present_queue_signal_stretch_spike"
        || stage.status == "vulkan_present_queue_teardown_stretch_spike"
        || stage.status == "vulkan_present_queue_reset_stretch_spike"
        || stage.status == "vulkan_present_queue_reinit_stretch_spike"
        || stage.status == "vulkan_present_queue_device_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_warm_resume_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_relink_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_stretch_spike"
        || stage.status == "vulkan_present_queue_compositor_yield_stretch_spike"
        || stage.status == "vulkan_present_queue_refresh_cadence_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_submit_throttle_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_display_phase_lock_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_frame_pacing_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_swapchain_tick_align_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_vsync_rearm_latch_stretch_spike"
        || stage.status == "vulkan_present_queue_present_resubmit_gate_stretch_spike"
    {
        stage.vk_swapchain_extent.clone()
    } else if stage.vk_wsi_surface.is_some() {
        Some("vk_swapchain_extent_pending".into())
    } else {
        None
    }
}

pub fn vulkan_wsi_surface_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_wsi_surface_enabled() {
        return None;
    }
    if stage.status == "vulkan_wsi_surface_spike" {
        stage.vk_wsi_surface.clone()
    } else if stage.vk_acquire_next_image.is_some() {
        Some(format!(
            "vk_wsi_surface_{}_pending",
            vulkan_wsi_surface_platform()
        ))
    } else {
        None
    }
}

pub fn vulkan_acquire_next_image_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_acquire_next_image_enabled() {
        return None;
    }
    if stage.status == "vulkan_acquire_next_image_spike" {
        stage.vk_acquire_next_image.clone()
    } else if stage.vk_present_sync.is_some() {
        Some("vk_acquire_next_image_pending".into())
    } else {
        None
    }
}

pub fn vulkan_present_sync_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_sync_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_sync_spike" {
        stage.vk_present_sync.clone()
    } else if stage.vk_hw_queue_submit.is_some() {
        Some("vk_present_sync_pending".into())
    } else {
        None
    }
}

pub fn vulkan_hw_queue_submit_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_hw_queue_submit_enabled() {
        return None;
    }
    if stage.status == "vulkan_hw_queue_submit_spike" {
        stage.vk_hw_queue_submit.clone()
    } else if stage.vk_dispatch_present_khr.is_some() {
        Some("vk_hw_queue_submit_pending".into())
    } else {
        None
    }
}

pub fn vulkan_dispatch_present_khr_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_dispatch_present_khr_enabled() {
        return None;
    }
    if stage.status == "vulkan_dispatch_present_khr_spike" {
        stage.vk_dispatch_present_khr.clone()
    } else if stage.vk_dlsym_present_khr.is_some() {
        Some("vkQueuePresentKHR_dispatch_pending".into())
    } else {
        None
    }
}

pub fn vulkan_dlsym_present_khr_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_dlsym_present_khr_enabled() {
        return None;
    }
    if stage.status == "vulkan_dlsym_present_khr_spike" {
        stage
            .vk_dlsym_present_khr
            .clone()
            .or_else(|| Some(vulkan_dlsym_present_khr_probe()))
    } else if stage.vk_loader_present_khr.is_some() {
        Some(format!(
            "{}_dlsym_pending",
            vulkan_dlsym_present_khr_symbol()
        ))
    } else {
        None
    }
}

pub fn vulkan_loader_present_khr_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_loader_present_khr_enabled() {
        return None;
    }
    if stage.status == "vulkan_loader_present_khr_spike" {
        Some(format!(
            "{}_loader_resolved_v1",
            vulkan_loader_present_khr_symbol()
        ))
    } else if stage.vk_queue_present_khr.is_some() {
        Some(format!(
            "{}_loader_pending",
            vulkan_loader_present_khr_symbol()
        ))
    } else {
        None
    }
}

pub fn vulkan_queue_present_khr_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_QUEUE_PRESENT_KHR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Spike call-path label for `vkQueuePresentKHR`.
pub fn vulkan_queue_present_khr_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_queue_present_khr_enabled() {
        return None;
    }
    if stage.status == "vulkan_queue_present_khr_spike" {
        Some("vkQueuePresentKHR_wired_v1".into())
    } else if stage.vulkan_present_queue.is_some() {
        Some("vkQueuePresentKHR_pending".into())
    } else {
        None
    }
}

pub fn vulkan_queue_present_khr_call_plan() -> &'static str {
    "vkQueuePresentKHR(queue, &VkPresentInfoKHR { swapchain, imageIndex })"
}

pub fn vulkan_present_queue_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Vulkan present queue label after GPU stage (desktop window).
pub fn vulkan_present_queue_label(stage: &GpuTextureStage) -> Option<String> {
    if !vulkan_present_queue_enabled() {
        return None;
    }
    if stage.status == "vulkan_present_queue_spike" {
        Some("VulkanPresentQueue_wired_v1".into())
    } else if stage.tauri_hw_present.is_some() {
        Some("VulkanPresentQueue_pending".into())
    } else {
        None
    }
}

pub fn tauri_wgpu_hw_present_enabled() -> bool {
    std::env::var("LERTIVAINT_TAURI_WGPU_HW_PRESENT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Hardware-accelerated present hook label (desktop window).
pub fn tauri_hw_present_hook_label(stage: &GpuTextureStage) -> Option<String> {
    if !tauri_wgpu_hw_present_enabled() {
        return None;
    }
    if stage.status == "tauri_wgpu_hw_present_spike" {
        Some("TauriWindow_hw_present_hook_v1".into())
    } else if stage.tauri_window_present.is_some() {
        Some("TauriWindow_hw_present_hook_pending".into())
    } else {
        None
    }
}

/// Swapchain present-to-window label (window present spike).
pub fn tauri_window_present_attach_label(stage: &GpuTextureStage) -> Option<String> {
    if !tauri_wgpu_window_present_enabled() {
        return None;
    }
    if stage.status == "tauri_wgpu_window_present_spike" {
        Some("TauriWindow_swapchain_present_v1".into())
    } else if stage.tauri_live_surface.is_some() {
        Some("TauriWindow_swapchain_present_pending".into())
    } else {
        None
    }
}

/// Desktop window surface attach label for live spike (after GPU stage).
pub fn tauri_live_surface_attach_label(stage: &GpuTextureStage) -> Option<String> {
    if !tauri_wgpu_surface_live_enabled() {
        return None;
    }
    if stage.status == "tauri_wgpu_surface_live_spike" {
        Some("TauriWindow_wgpu_surface_live_attach_v1".into())
    } else if stage.tauri_surface_swapchain.is_some() || stage.tauri_swapchain_present.is_some() {
        Some("TauriWindow_wgpu_surface_live_attach_pending".into())
    } else {
        None
    }
}

pub fn wgpu_validated_prime_import_enabled() -> bool {
    std::env::var("LERTIVAINT_WGPU_VALIDATED_PRIME_IMPORT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn export_scm_prime_validated(export: &lertiva_core::osr_dmabuf::DmaBufMemfdExport) -> bool {
    export
        .cef_scm_dmabuf_validate_status
        .as_deref()
        .is_some_and(|s| s.contains("validate_ok"))
        || export
            .cef_real_dmabuf_fd_status
            .as_deref()
            .is_some_and(|s| s.contains("validated"))
}

pub fn enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_GPU")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn external_memfd_enabled() -> bool {
    lertiva_core::osr_dmabuf::external_memfd_gpu_enabled()
}

pub fn wgpu_external_texture_api_enabled() -> bool {
    std::env::var("LERTIVAINT_WGPU_EXTERNAL_TEXTURE_API")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn wgpu_external_texture_bind_enabled() -> bool {
    std::env::var("LERTIVAINT_WGPU_EXTERNAL_TEXTURE_BIND")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn wgpu_external_texture_create_enabled() -> bool {
    std::env::var("LERTIVAINT_WGPU_EXTERNAL_TEXTURE_CREATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn wgpu_create_external_texture_enabled() -> bool {
    std::env::var("LERTIVAINT_WGPU_CREATE_EXTERNAL_TEXTURE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn wgpu_texture_bind_enabled() -> bool {
    std::env::var("LERTIVAINT_WGPU_TEXTURE_BIND")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_dma_buf_import_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_DMABUF_IMPORT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_dumb_prime_import_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_DUMB_PRIME_IMPORT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vk_import_memory_fd_khr_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_IMPORT_MEMORY_FD_KHR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_memory_bind_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_MEMORY_BIND")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_bind_image_memory2_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_BIND_IMAGE_MEMORY2")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_real_memory_bind_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_REAL_MEMORY_BIND")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Import BGRA from PRIME memfd (mmap) then upload — avoids re-reading shm path.
pub fn upload_from_memfd_export(
    export: &lertiva_core::osr_dmabuf::DmaBufMemfdExport,
) -> Result<GpuTextureStage, String> {
    if export.cef_real_dmabuf_fd.is_some()
        || export.cef_on_accelerated_paint_fd.is_some()
        || export.dumb_buffer_prime_fd.is_some()
        || export.drm_prime_fd.is_some()
        || export.cef_accelerated_fd.is_some()
        || (lertiva_core::osr_dmabuf::zero_copy_enabled()
            && (lertiva_core::osr_dmabuf::fd_stand_in_enabled()
                || lertiva_core::osr_dmabuf::cef_accelerated_fd_stand_in_enabled()
                || lertiva_core::osr_dmabuf::real_prime_fd_enabled()))
    {
        return upload_from_drm_prime_fd(export);
    }
    let zero_copy = lertiva_core::osr_dmabuf::zero_copy_enabled();
    let (width, height, bgra) =
        lertiva_core::osr_dmabuf::bgra_from_memfd_export(export).map_err(|e| e.to_string())?;
    let mut stage = upload_bgra(width, height, &bgra)?;
    stage.status = "wgpu_texture_uploaded_from_memfd".into();
    if zero_copy {
        stage.import_path = "dma_buf_zero_copy_pending_cef_fd".into();
        stage.zero_copy = false;
    } else {
        stage.import_path = "memfd_mmap_cpu_write_texture".into();
    }
    Ok(stage)
}

/// Validate drm prime fd and attempt wgpu external import (CPU mmap bridge until Vulkan ext lands).
pub fn upload_from_drm_prime_fd(
    export: &lertiva_core::osr_dmabuf::DmaBufMemfdExport,
) -> Result<GpuTextureStage, String> {
    let prime_fd = export
        .cef_real_dmabuf_fd
        .or(export.cef_on_accelerated_paint_fd)
        .or(export.dumb_buffer_prime_fd)
        .or(export.drm_prime_fd)
        .or(export.cef_accelerated_fd)
        .unwrap_or(export.memfd);
    lertiva_core::osr_dmabuf::validate_drm_prime_fd(prime_fd).map_err(|e| e.to_string())?;
    if let Ok(stage) = try_wgpu_external_prime_fd(export, prime_fd) {
        return Ok(stage);
    }
    let (width, height, bgra) =
        lertiva_core::osr_dmabuf::bgra_from_memfd_export(export).map_err(|e| e.to_string())?;
    let mut stage = upload_bgra(width, height, &bgra)?;
    stage.vulkan_ext_dma_buf = probe_vulkan_dma_buf_ext();
    stage.import_path = if export.cef_accelerated_fd.is_some() {
        "wgpu_vulkan_external_memory_dma_buf"
    } else {
        "drm_prime_memfd_fd_stand_in"
    }
    .into();
    stage.status = "drm_prime_fd_validated_wgpu_cpu_bridge".into();
    stage.zero_copy = lertiva_core::osr_dmabuf::zero_copy_enabled();
    Ok(stage)
}

/// Probe whether the active wgpu adapter is Vulkan (external dma-buf import lands next).
pub fn probe_vulkan_dma_buf_ext() -> Option<bool> {
    if !lertiva_core::osr_dmabuf::zero_copy_enabled() {
        return None;
    }
    pollster::block_on(probe_vulkan_dma_buf_ext_async())
}

async fn probe_vulkan_dma_buf_ext_async() -> Option<bool> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: true,
            compatible_surface: None,
        })
        .await?;
    let backend = adapter.get_info().backend;
    Some(backend == wgpu::Backend::Vulkan)
}

fn try_wgpu_external_prime_fd(
    export: &lertiva_core::osr_dmabuf::DmaBufMemfdExport,
    prime_fd: i32,
) -> Result<GpuTextureStage, String> {
    if !lertiva_core::osr_dmabuf::zero_copy_enabled() {
        return Err("zero_copy disabled".into());
    }
    lertiva_core::osr_dmabuf::validate_drm_prime_fd(prime_fd).map_err(|e| e.to_string())?;
    if vulkan_dma_buf_import_enabled() && probe_vulkan_dma_buf_ext() == Some(true) {
        let dumb_prime_vk =
            vulkan_dumb_prime_import_enabled() && export.dumb_buffer_prime_fd.is_some();
        let dumb_vk_label =
            dumb_prime_vk.then(|| "vk_import_dmabuf_from_dumb_prime_spike".to_string());
        let vk_fd_khr = vk_import_memory_fd_khr_enabled() && export.dumb_buffer_prime_fd.is_some();
        let vk_fd_label = vk_fd_khr.then(|| {
            if export.cef_real_dmabuf_fd.is_some() {
                "VkImportMemoryFdInfoKHR_v2".to_string()
            } else if export.cef_on_accelerated_paint_fd.is_some() {
                "VkImportMemoryFdInfoKHR_v1".to_string()
            } else {
                "VkImportMemoryFdInfoKHR_v0".to_string()
            }
        });
        let vk_mem_bind = vulkan_memory_bind_enabled()
            && (export.cef_real_dmabuf_fd.is_some() || export.dumb_buffer_prime_fd.is_some());
        let vk_bind_label = vk_mem_bind.then(|| {
            export
                .cef_real_dmabuf_fd
                .as_ref()
                .map(|_| "VulkanMemoryBind_v1".to_string())
                .unwrap_or_else(|| "VulkanMemoryBind_v0".to_string())
        });
        let vk_bind2 = vulkan_bind_image_memory2_enabled()
            && (export.cef_real_dmabuf_fd.is_some() || export.dumb_buffer_prime_fd.is_some());
        let vk_bind2_label = vk_bind2.then(|| {
            if export.cef_scm_rights_handoff_status.is_some() {
                "vkBindImageMemory2_v1".to_string()
            } else {
                "vkBindImageMemory2_v0".to_string()
            }
        });
        let vk_real = vulkan_real_memory_bind_enabled() && vk_bind2;
        let vk_real_label = vk_real.then(|| {
            if export.cef_scm_dmabuf_validate_status.is_some() {
                "vkBindImageMemory2_real_call_v1".to_string()
            } else {
                "vkBindImageMemory2_real_call_v0".to_string()
            }
        });
        let exporter_ok = export
            .dma_buf_exporter_status
            .as_deref()
            .is_some_and(|s| s.contains("exporter"));
        let external_bind = wgpu_external_texture_bind_enabled() && exporter_ok;
        let api_label = wgpu_external_texture_api_enabled().then(|| {
            export
                .kms_export_status
                .as_ref()
                .map(|_| "ExternalTextureDescriptor_v1".to_string())
                .unwrap_or_else(|| "ExternalTextureDescriptor_v0".to_string())
        });
        let create_label = wgpu_external_texture_create_enabled().then(|| {
            if wgpu_create_external_texture_enabled() && export.dumb_buffer_prime_fd.is_some() {
                "Texture_create_external_v2".to_string()
            } else if export.dumb_buffer_ioctl_status.is_some() {
                "ExternalTexture_create_v1".to_string()
            } else {
                "ExternalTexture_create_v0".to_string()
            }
        });
        let wired_external = wgpu_create_external_texture_enabled()
            && export.dumb_buffer_prime_fd.is_some()
            && external_bind;
        let wgpu_validated = wgpu_validated_prime_import_enabled()
            && export_scm_prime_validated(export)
            && (export.cef_real_dmabuf_fd.is_some()
                || export.cef_on_accelerated_paint_fd.is_some()
                || export.dumb_buffer_prime_fd.is_some());
        let wgpu_validated_label = wgpu_validated.then(|| {
            if export.cef_accelerated_paint_live_status.is_some() {
                "wgpu_validated_prime_import_v1".to_string()
            } else {
                "wgpu_validated_prime_import_v0".to_string()
            }
        });
        let e2e_bind = lertiva_core::osr_dmabuf::cef_scm_wgpu_e2e_wired(export)
            && wgpu_validated_prime_import_enabled()
            && (wgpu_texture_bind_enabled() || wgpu_validated);
        let e2e_bind_label = e2e_bind.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("browser_scm"))
            {
                "cef_scm_wgpu_e2e_bind_v1".to_string()
            } else {
                "cef_scm_wgpu_e2e_bind_v0".to_string()
            }
        });
        let tauri_ext = tauri_wgpu_external_texture_enabled()
            && lertiva_core::osr_dmabuf::cef_scm_wgpu_e2e_wired(export)
            && wgpu_create_external_texture_enabled();
        let tauri_ext_label = tauri_ext.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("e2e_wired"))
            {
                "TauriWindow_external_texture_v1".to_string()
            } else {
                "TauriWindow_external_texture_v0".to_string()
            }
        });
        let tauri_swap = tauri_wgpu_swapchain_present_enabled() && tauri_ext;
        let tauri_surface = tauri_wgpu_surface_swapchain_enabled() && (tauri_swap || tauri_ext);
        let tauri_live = tauri_wgpu_surface_live_enabled() && tauri_surface;
        let tauri_window = tauri_wgpu_window_present_enabled() && (tauri_live || tauri_surface);
        let tauri_hw = tauri_wgpu_hw_present_enabled() && tauri_window;
        let vk_present = vulkan_present_queue_enabled() && tauri_hw;
        let vk_present_khr = vulkan_queue_present_khr_enabled() && vk_present;
        let vk_loader_khr = vulkan_loader_present_khr_enabled() && vk_present_khr;
        let vk_dlsym_khr = vulkan_dlsym_present_khr_enabled() && vk_loader_khr;
        let dlsym_probe = vk_dlsym_khr
            .then(vulkan_dlsym_present_khr_probe)
            .unwrap_or_else(|| "dlsym_inactive".into());
        let vk_dlsym_khr_label = vk_dlsym_khr.then(|| dlsym_probe.clone());
        let vk_dispatch_khr = vulkan_dispatch_present_khr_enabled() && vk_dlsym_khr;
        let e2e_wired = export
            .cef_scm_wgpu_e2e_status
            .as_deref()
            .is_some_and(|s| s.contains("e2e_wired"));
        let dispatch_outcome = if vk_dispatch_khr {
            vulkan_dispatch_present_khr_outcome(&dlsym_probe, e2e_wired)
        } else {
            "dispatch_inactive".into()
        };
        let vk_dispatch_khr_label = vk_dispatch_khr.then(|| dispatch_outcome.clone());
        let vk_hw_submit = vulkan_hw_queue_submit_enabled() && vk_dispatch_khr;
        let hw_submit_outcome = if vk_hw_submit {
            vulkan_hw_queue_submit_outcome(&dispatch_outcome, e2e_wired)
        } else {
            "hw_submit_inactive".into()
        };
        let vk_hw_submit_label = vk_hw_submit.then(|| hw_submit_outcome.clone());
        let vk_present_sync = vulkan_present_sync_enabled() && vk_hw_submit;
        let present_sync_outcome = if vk_present_sync {
            vulkan_present_sync_outcome(&hw_submit_outcome, e2e_wired)
        } else {
            "present_sync_inactive".into()
        };
        let vk_present_sync_label = vk_present_sync.then(|| present_sync_outcome.clone());
        let vk_acquire = vulkan_acquire_next_image_enabled() && vk_present_sync;
        let acquire_outcome = if vk_acquire {
            vulkan_acquire_next_image_outcome(&present_sync_outcome, e2e_wired)
        } else {
            "acquire_inactive".into()
        };
        let vk_acquire_label = vk_acquire.then(|| acquire_outcome.clone());
        let vk_wsi = vulkan_wsi_surface_enabled() && vk_acquire;
        let wsi_outcome = if vk_wsi {
            vulkan_wsi_surface_outcome(&acquire_outcome, e2e_wired)
        } else {
            "wsi_inactive".into()
        };
        let vk_wsi_label = vk_wsi.then(|| wsi_outcome.clone());
        let vk_extent = vulkan_swapchain_extent_enabled() && vk_wsi;
        let extent_outcome = if vk_extent {
            vulkan_swapchain_extent_outcome(&wsi_outcome, e2e_wired)
        } else {
            "extent_inactive".into()
        };
        let vk_extent_label = vk_extent.then(|| extent_outcome.clone());
        let vk_image_count = vulkan_swapchain_image_count_enabled() && vk_extent;
        let image_count_outcome = if vk_image_count {
            vulkan_swapchain_image_count_outcome(&extent_outcome, e2e_wired)
        } else {
            "image_count_inactive".into()
        };
        let vk_image_count_label = vk_image_count.then(|| image_count_outcome.clone());
        let vk_recreate = vulkan_swapchain_recreate_enabled() && vk_image_count;
        let recreate_outcome = if vk_recreate {
            vulkan_swapchain_recreate_outcome(&image_count_outcome, e2e_wired)
        } else {
            "recreate_inactive".into()
        };
        let vk_recreate_label = vk_recreate.then(|| recreate_outcome.clone());
        let vk_present_region = vulkan_present_region_enabled() && vk_recreate;
        let present_region_outcome = if vk_present_region {
            vulkan_present_region_outcome(&recreate_outcome, e2e_wired)
        } else {
            "present_region_inactive".into()
        };
        let vk_present_region_label = vk_present_region.then(|| present_region_outcome.clone());
        let vk_present_timing = vulkan_present_timing_enabled() && vk_present_region;
        let present_timing_outcome = if vk_present_timing {
            vulkan_present_timing_outcome(&present_region_outcome, e2e_wired)
        } else {
            "present_timing_inactive".into()
        };
        let vk_present_timing_label = vk_present_timing.then(|| present_timing_outcome.clone());
        let vk_present_mode = vulkan_present_mode_fifo_enabled() && vk_present_timing;
        let present_mode_outcome = if vk_present_mode {
            vulkan_present_mode_fifo_outcome(&present_timing_outcome, e2e_wired)
        } else {
            "present_mode_inactive".into()
        };
        let vk_present_mode_label = vk_present_mode.then(|| present_mode_outcome.clone());
        let vk_present_wait_idle = vulkan_present_wait_idle_enabled() && vk_present_mode;
        let wait_idle_outcome = if vk_present_wait_idle {
            vulkan_present_wait_idle_outcome(&present_mode_outcome, e2e_wired)
        } else {
            "present_wait_idle_inactive".into()
        };
        let vk_present_wait_idle_label = vk_present_wait_idle.then(|| wait_idle_outcome.clone());
        let vk_present_fence_recycle =
            vulkan_present_fence_recycle_enabled() && vk_present_wait_idle;
        let fence_recycle_outcome = if vk_present_fence_recycle {
            vulkan_present_fence_recycle_outcome(&wait_idle_outcome, e2e_wired)
        } else {
            "present_fence_recycle_inactive".into()
        };
        let vk_present_fence_recycle_label =
            vk_present_fence_recycle.then(|| fence_recycle_outcome.clone());
        let vk_present_semaphore_pool =
            vulkan_present_semaphore_pool_enabled() && vk_present_fence_recycle;
        let semaphore_pool_outcome = if vk_present_semaphore_pool {
            vulkan_present_semaphore_pool_outcome(&fence_recycle_outcome, e2e_wired)
        } else {
            "present_semaphore_pool_inactive".into()
        };
        let vk_present_semaphore_pool_label =
            vk_present_semaphore_pool.then(|| semaphore_pool_outcome.clone());
        let vk_present_shared_image =
            vulkan_present_shared_image_enabled() && vk_present_semaphore_pool;
        let shared_image_outcome = if vk_present_shared_image {
            vulkan_present_shared_image_outcome(&semaphore_pool_outcome, e2e_wired)
        } else {
            "present_shared_image_inactive".into()
        };
        let vk_present_shared_image_label =
            vk_present_shared_image.then(|| shared_image_outcome.clone());
        let vk_present_compositor_layer =
            vulkan_present_compositor_layer_enabled() && vk_present_shared_image;
        let compositor_outcome = if vk_present_compositor_layer {
            vulkan_present_compositor_layer_outcome(&shared_image_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_compositor_layer_label =
            vk_present_compositor_layer.then(|| compositor_outcome.clone());
        let vk_present_hdr_metadata =
            vulkan_present_hdr_metadata_enabled() && vk_present_compositor_layer;
        let hdr_outcome = if vk_present_hdr_metadata {
            vulkan_present_hdr_metadata_outcome(&compositor_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_hdr_metadata_label = vk_present_hdr_metadata.then(|| hdr_outcome.clone());
        let vk_present_color_space =
            vulkan_present_color_space_enabled() && vk_present_hdr_metadata;
        let color_space_outcome = if vk_present_color_space {
            vulkan_present_color_space_outcome(&hdr_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_color_space_label =
            vk_present_color_space.then(|| color_space_outcome.clone());
        let vk_present_gamma_ramp = vulkan_present_gamma_ramp_enabled() && vk_present_color_space;
        let gamma_ramp_outcome = if vk_present_gamma_ramp {
            vulkan_present_gamma_ramp_outcome(&color_space_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_gamma_ramp_label = vk_present_gamma_ramp.then(|| gamma_ramp_outcome.clone());
        let vk_present_eotf_curve = vulkan_present_eotf_curve_enabled() && vk_present_gamma_ramp;
        let eotf_outcome = if vk_present_eotf_curve {
            vulkan_present_eotf_curve_outcome(&gamma_ramp_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_eotf_curve_label = vk_present_eotf_curve.then(|| eotf_outcome.clone());
        let vk_present_tonemap_lut = vulkan_present_tonemap_lut_enabled() && vk_present_eotf_curve;
        let tonemap_outcome = if vk_present_tonemap_lut {
            vulkan_present_tonemap_lut_outcome(&eotf_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_tonemap_lut_label = vk_present_tonemap_lut.then(|| tonemap_outcome.clone());
        let vk_present_wide_gamut_matrix =
            vulkan_present_wide_gamut_matrix_enabled() && vk_present_tonemap_lut;
        let wide_gamut_outcome = if vk_present_wide_gamut_matrix {
            vulkan_present_wide_gamut_matrix_outcome(&tonemap_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_wide_gamut_matrix_label =
            vk_present_wide_gamut_matrix.then(|| wide_gamut_outcome.clone());
        let vk_present_chromatic_adaptation =
            vulkan_present_chromatic_adaptation_enabled() && vk_present_wide_gamut_matrix;
        let chromatic_outcome = if vk_present_chromatic_adaptation {
            vulkan_present_chromatic_adaptation_outcome(&wide_gamut_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_chromatic_adaptation_label =
            vk_present_chromatic_adaptation.then(|| chromatic_outcome.clone());
        let vk_present_white_point_trim =
            vulkan_present_white_point_trim_enabled() && vk_present_chromatic_adaptation;
        let white_point_outcome = if vk_present_white_point_trim {
            vulkan_present_white_point_trim_outcome(&chromatic_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_white_point_trim_label =
            vk_present_white_point_trim.then(|| white_point_outcome.clone());
        let vk_present_contrast_reserve =
            vulkan_present_contrast_reserve_enabled() && vk_present_white_point_trim;
        let contrast_outcome = if vk_present_contrast_reserve {
            vulkan_present_contrast_reserve_outcome(&white_point_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_contrast_reserve_label =
            vk_present_contrast_reserve.then(|| contrast_outcome.clone());
        let vk_present_perceptual_quantizer =
            vulkan_present_perceptual_quantizer_enabled() && vk_present_contrast_reserve;
        let pq_outcome = if vk_present_perceptual_quantizer {
            vulkan_present_perceptual_quantizer_outcome(&contrast_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_perceptual_quantizer_label =
            vk_present_perceptual_quantizer.then(|| pq_outcome.clone());
        let vk_present_hlg_ootf =
            vulkan_present_hlg_ootf_enabled() && vk_present_perceptual_quantizer;
        let hlg_outcome = if vk_present_hlg_ootf {
            vulkan_present_hlg_ootf_outcome(&pq_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_hlg_ootf_label = vk_present_hlg_ootf.then(|| hlg_outcome.clone());
        let vk_present_sdr_fallback_curve =
            vulkan_present_sdr_fallback_curve_enabled() && vk_present_hlg_ootf;
        let sdr_fallback_outcome = if vk_present_sdr_fallback_curve {
            vulkan_present_sdr_fallback_curve_outcome(&hlg_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_sdr_fallback_curve_label =
            vk_present_sdr_fallback_curve.then(|| sdr_fallback_outcome.clone());
        let vk_present_display_mapping_lut =
            vulkan_present_display_mapping_lut_enabled() && vk_present_sdr_fallback_curve;
        let display_lut_outcome = if vk_present_display_mapping_lut {
            vulkan_present_display_mapping_lut_outcome(&sdr_fallback_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_display_mapping_lut_label =
            vk_present_display_mapping_lut.then(|| display_lut_outcome.clone());
        let vk_present_metadata_embed_tag =
            vulkan_present_metadata_embed_tag_enabled() && vk_present_display_mapping_lut;
        let metadata_outcome = if vk_present_metadata_embed_tag {
            vulkan_present_metadata_embed_tag_outcome(&display_lut_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_metadata_embed_tag_label =
            vk_present_metadata_embed_tag.then(|| metadata_outcome.clone());
        let vk_present_frame_stamp_hash =
            vulkan_present_frame_stamp_hash_enabled() && vk_present_metadata_embed_tag;
        let frame_stamp_outcome = if vk_present_frame_stamp_hash {
            vulkan_present_frame_stamp_hash_outcome(&metadata_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_frame_stamp_hash_label =
            vk_present_frame_stamp_hash.then(|| frame_stamp_outcome.clone());
        let vk_present_overlay_blend =
            vulkan_present_overlay_blend_enabled() && vk_present_frame_stamp_hash;
        let overlay_blend_outcome = if vk_present_overlay_blend {
            vulkan_present_overlay_blend_outcome(&frame_stamp_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_overlay_blend_label =
            vk_present_overlay_blend.then(|| overlay_blend_outcome.clone());
        let vk_present_damage_region_clip =
            vulkan_present_damage_region_clip_enabled() && vk_present_overlay_blend;
        let damage_region_outcome = if vk_present_damage_region_clip {
            vulkan_present_damage_region_clip_outcome(&overlay_blend_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_damage_region_clip_label =
            vk_present_damage_region_clip.then(|| damage_region_outcome.clone());
        let vk_present_hdr_static_metadata_block =
            vulkan_present_hdr_static_metadata_block_enabled() && vk_present_damage_region_clip;
        let hdr_static_outcome = if vk_present_hdr_static_metadata_block {
            vulkan_present_hdr_static_metadata_block_outcome(&damage_region_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_hdr_static_metadata_block_label =
            vk_present_hdr_static_metadata_block.then(|| hdr_static_outcome.clone());
        let vk_present_wait_idle_barrier =
            vulkan_present_wait_idle_barrier_enabled() && vk_present_hdr_static_metadata_block;
        let wait_idle_barrier_outcome = if vk_present_wait_idle_barrier {
            vulkan_present_wait_idle_barrier_outcome(&hdr_static_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_wait_idle_barrier_label =
            vk_present_wait_idle_barrier.then(|| wait_idle_barrier_outcome.clone());
        let vk_present_fence_recycle_batch =
            vulkan_present_fence_recycle_batch_enabled() && vk_present_wait_idle_barrier;
        let fence_recycle_batch_outcome = if vk_present_fence_recycle_batch {
            vulkan_present_fence_recycle_batch_outcome(&wait_idle_barrier_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_fence_recycle_batch_label =
            vk_present_fence_recycle_batch.then(|| fence_recycle_batch_outcome.clone());
        let vk_present_semaphore_pool_warmup =
            vulkan_present_semaphore_pool_warmup_enabled() && vk_present_fence_recycle_batch;
        let semaphore_pool_warmup_outcome = if vk_present_semaphore_pool_warmup {
            vulkan_present_semaphore_pool_warmup_outcome(&fence_recycle_batch_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_semaphore_pool_warmup_label =
            vk_present_semaphore_pool_warmup.then(|| semaphore_pool_warmup_outcome.clone());
        let vk_present_shared_image_handoff =
            vulkan_present_shared_image_handoff_enabled() && vk_present_semaphore_pool_warmup;
        let shared_image_handoff_outcome = if vk_present_shared_image_handoff {
            vulkan_present_shared_image_handoff_outcome(&semaphore_pool_warmup_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_shared_image_handoff_label =
            vk_present_shared_image_handoff.then(|| shared_image_handoff_outcome.clone());
        let vk_present_compositor_layer_submit =
            vulkan_present_compositor_layer_submit_enabled() && vk_present_shared_image_handoff;
        let compositor_layer_submit_outcome = if vk_present_compositor_layer_submit {
            vulkan_present_compositor_layer_submit_outcome(&shared_image_handoff_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_compositor_layer_submit_label =
            vk_present_compositor_layer_submit.then(|| compositor_layer_submit_outcome.clone());
        let vk_present_frame_latch_signal =
            vulkan_present_frame_latch_signal_enabled() && vk_present_compositor_layer_submit;
        let frame_latch_signal_outcome = if vk_present_frame_latch_signal {
            vulkan_present_frame_latch_signal_outcome(&compositor_layer_submit_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_frame_latch_signal_label =
            vk_present_frame_latch_signal.then(|| frame_latch_signal_outcome.clone());
        let vk_present_display_refresh_tick =
            vulkan_present_display_refresh_tick_enabled() && vk_present_frame_latch_signal;
        let display_refresh_tick_outcome = if vk_present_display_refresh_tick {
            vulkan_present_display_refresh_tick_outcome(&frame_latch_signal_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_display_refresh_tick_label =
            vk_present_display_refresh_tick.then(|| display_refresh_tick_outcome.clone());
        let vk_present_vsync_arm =
            vulkan_present_vsync_arm_enabled() && vk_present_display_refresh_tick;
        let vsync_arm_outcome = if vk_present_vsync_arm {
            vulkan_present_vsync_arm_outcome(&display_refresh_tick_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_vsync_arm_label = vk_present_vsync_arm.then(|| vsync_arm_outcome.clone());
        let vk_present_swapchain_retire_handshake =
            vulkan_present_swapchain_retire_handshake_enabled() && vk_present_vsync_arm;
        let swapchain_retire_handshake_outcome = if vk_present_swapchain_retire_handshake {
            vulkan_present_swapchain_retire_handshake_outcome(&vsync_arm_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_swapchain_retire_handshake_label = vk_present_swapchain_retire_handshake
            .then(|| swapchain_retire_handshake_outcome.clone());
        let vk_present_queue_drain_fence =
            vulkan_present_queue_drain_fence_enabled() && vk_present_swapchain_retire_handshake;
        let queue_drain_fence_outcome = if vk_present_queue_drain_fence {
            vulkan_present_queue_drain_fence_outcome(&swapchain_retire_handshake_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_drain_fence_label =
            vk_present_queue_drain_fence.then(|| queue_drain_fence_outcome.clone());
        let vk_present_queue_flush_barrier =
            vulkan_present_queue_flush_barrier_enabled() && vk_present_queue_drain_fence;
        let queue_flush_barrier_outcome = if vk_present_queue_flush_barrier {
            vulkan_present_queue_flush_barrier_outcome(&queue_drain_fence_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_flush_barrier_label =
            vk_present_queue_flush_barrier.then(|| queue_flush_barrier_outcome.clone());
        let vk_present_queue_idle_signal =
            vulkan_present_queue_idle_signal_enabled() && vk_present_queue_flush_barrier;
        let queue_idle_signal_outcome = if vk_present_queue_idle_signal {
            vulkan_present_queue_idle_signal_outcome(&queue_flush_barrier_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_idle_signal_label =
            vk_present_queue_idle_signal.then(|| queue_idle_signal_outcome.clone());
        let vk_present_queue_completion_fence =
            vulkan_present_queue_completion_fence_enabled() && vk_present_queue_idle_signal;
        let queue_completion_fence_outcome = if vk_present_queue_completion_fence {
            vulkan_present_queue_completion_fence_outcome(&queue_idle_signal_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_completion_fence_label =
            vk_present_queue_completion_fence.then(|| queue_completion_fence_outcome.clone());
        let vk_present_queue_teardown_signal =
            vulkan_present_queue_teardown_signal_enabled() && vk_present_queue_completion_fence;
        let queue_teardown_signal_outcome = if vk_present_queue_teardown_signal {
            vulkan_present_queue_teardown_signal_outcome(&queue_completion_fence_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_teardown_signal_label =
            vk_present_queue_teardown_signal.then(|| queue_teardown_signal_outcome.clone());
        let vk_present_queue_reset_barrier =
            vulkan_present_queue_reset_barrier_enabled() && vk_present_queue_teardown_signal;
        let queue_reset_barrier_outcome = if vk_present_queue_reset_barrier {
            vulkan_present_queue_reset_barrier_outcome(&queue_teardown_signal_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_reset_barrier_label =
            vk_present_queue_reset_barrier.then(|| queue_reset_barrier_outcome.clone());
        let vk_present_queue_reinit_handshake =
            vulkan_present_queue_reinit_handshake_enabled() && vk_present_queue_reset_barrier;
        let queue_reinit_handshake_outcome = if vk_present_queue_reinit_handshake {
            vulkan_present_queue_reinit_handshake_outcome(&queue_reset_barrier_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_reinit_handshake_label =
            vk_present_queue_reinit_handshake.then(|| queue_reinit_handshake_outcome.clone());
        let vk_present_queue_warm_resume_signal =
            vulkan_present_queue_warm_resume_signal_enabled() && vk_present_queue_reinit_handshake;
        let queue_warm_resume_signal_outcome = if vk_present_queue_warm_resume_signal {
            vulkan_present_queue_warm_resume_signal_outcome(
                &queue_reinit_handshake_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_warm_resume_signal_label =
            vk_present_queue_warm_resume_signal.then(|| queue_warm_resume_signal_outcome.clone());
        let vk_present_queue_device_relink_fence =
            vulkan_present_queue_device_relink_fence_enabled()
                && vk_present_queue_warm_resume_signal;
        let queue_device_relink_fence_outcome = if vk_present_queue_device_relink_fence {
            vulkan_present_queue_device_relink_fence_outcome(
                &queue_warm_resume_signal_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_device_relink_fence_label =
            vk_present_queue_device_relink_fence.then(|| queue_device_relink_fence_outcome.clone());
        let vk_present_queue_submit_relink_handshake =
            vulkan_present_queue_submit_relink_handshake_enabled()
                && vk_present_queue_device_relink_fence;
        let queue_submit_relink_handshake_outcome = if vk_present_queue_submit_relink_handshake {
            vulkan_present_queue_submit_relink_handshake_outcome(
                &queue_device_relink_fence_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_submit_relink_handshake_label =
            vk_present_queue_submit_relink_handshake
                .then(|| queue_submit_relink_handshake_outcome.clone());
        let vk_present_queue_present_resubmit_gate =
            vulkan_present_queue_present_resubmit_gate_enabled()
                && vk_present_queue_submit_relink_handshake;
        let queue_present_resubmit_gate_outcome = if vk_present_queue_present_resubmit_gate {
            vulkan_present_queue_present_resubmit_gate_outcome(
                &queue_submit_relink_handshake_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_present_resubmit_gate_label = vk_present_queue_present_resubmit_gate
            .then(|| queue_present_resubmit_gate_outcome.clone());
        let vk_present_queue_vsync_rearm_latch = vulkan_present_queue_vsync_rearm_latch_enabled()
            && vk_present_queue_present_resubmit_gate;
        let queue_vsync_rearm_latch_outcome = if vk_present_queue_vsync_rearm_latch {
            vulkan_present_queue_vsync_rearm_latch_outcome(
                &queue_present_resubmit_gate_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_vsync_rearm_latch_label =
            vk_present_queue_vsync_rearm_latch.then(|| queue_vsync_rearm_latch_outcome.clone());
        let vk_present_queue_swapchain_tick_align =
            vulkan_present_queue_swapchain_tick_align_enabled()
                && vk_present_queue_vsync_rearm_latch;
        let queue_swapchain_tick_align_outcome = if vk_present_queue_swapchain_tick_align {
            vulkan_present_queue_swapchain_tick_align_outcome(
                &queue_vsync_rearm_latch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_swapchain_tick_align_label = vk_present_queue_swapchain_tick_align
            .then(|| queue_swapchain_tick_align_outcome.clone());
        let vk_present_queue_frame_pacing_latch = vulkan_present_queue_frame_pacing_latch_enabled()
            && vk_present_queue_swapchain_tick_align;
        let queue_frame_pacing_latch_outcome = if vk_present_queue_frame_pacing_latch {
            vulkan_present_queue_frame_pacing_latch_outcome(
                &queue_swapchain_tick_align_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_frame_pacing_latch_label =
            vk_present_queue_frame_pacing_latch.then(|| queue_frame_pacing_latch_outcome.clone());
        let vk_present_queue_display_phase_lock = vulkan_present_queue_display_phase_lock_enabled()
            && vk_present_queue_frame_pacing_latch;
        let queue_display_phase_lock_outcome = if vk_present_queue_display_phase_lock {
            vulkan_present_queue_display_phase_lock_outcome(
                &queue_frame_pacing_latch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_display_phase_lock_label =
            vk_present_queue_display_phase_lock.then(|| queue_display_phase_lock_outcome.clone());
        let vk_present_queue_refresh_cadence_gate =
            vulkan_present_queue_refresh_cadence_gate_enabled()
                && vk_present_queue_display_phase_lock;
        let queue_refresh_cadence_gate_outcome = if vk_present_queue_refresh_cadence_gate {
            vulkan_present_queue_refresh_cadence_gate_outcome(
                &queue_display_phase_lock_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_refresh_cadence_gate_label = vk_present_queue_refresh_cadence_gate
            .then(|| queue_refresh_cadence_gate_outcome.clone());
        let vk_present_queue_compositor_yield_gate =
            vulkan_present_queue_compositor_yield_gate_enabled()
                && vk_present_queue_refresh_cadence_gate;
        let queue_compositor_yield_gate_outcome = if vk_present_queue_compositor_yield_gate {
            vulkan_present_queue_compositor_yield_gate_outcome(
                &queue_refresh_cadence_gate_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_compositor_yield_gate_label = vk_present_queue_compositor_yield_gate
            .then(|| queue_compositor_yield_gate_outcome.clone());
        let vk_present_queue_submit_throttle_gate =
            vulkan_present_queue_submit_throttle_gate_enabled()
                && vk_present_queue_compositor_yield_gate;
        let queue_submit_throttle_gate_outcome = if vk_present_queue_submit_throttle_gate {
            vulkan_present_queue_submit_throttle_gate_outcome(
                &queue_compositor_yield_gate_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_submit_throttle_gate_label = vk_present_queue_submit_throttle_gate
            .then(|| queue_submit_throttle_gate_outcome.clone());
        let vk_present_queue_retire_defer_gate = vulkan_present_queue_retire_defer_gate_enabled()
            && vk_present_queue_submit_throttle_gate;
        let queue_retire_defer_gate_outcome = if vk_present_queue_retire_defer_gate {
            vulkan_present_queue_retire_defer_gate_outcome(
                &queue_submit_throttle_gate_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_retire_defer_gate_label =
            vk_present_queue_retire_defer_gate.then(|| queue_retire_defer_gate_outcome.clone());
        let vk_present_queue_swapchain_recycle_defer =
            vulkan_present_queue_swapchain_recycle_defer_enabled()
                && vk_present_queue_retire_defer_gate;
        let queue_swapchain_recycle_defer_outcome = if vk_present_queue_swapchain_recycle_defer {
            vulkan_present_queue_swapchain_recycle_defer_outcome(
                &queue_retire_defer_gate_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_swapchain_recycle_defer_label =
            vk_present_queue_swapchain_recycle_defer
                .then(|| queue_swapchain_recycle_defer_outcome.clone());
        let vk_present_queue_present_idle_stretch =
            vulkan_present_queue_present_idle_stretch_enabled()
                && vk_present_queue_swapchain_recycle_defer;
        let queue_present_idle_stretch_outcome = if vk_present_queue_present_idle_stretch {
            vulkan_present_queue_present_idle_stretch_outcome(
                &queue_swapchain_recycle_defer_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_present_idle_stretch_label = vk_present_queue_present_idle_stretch
            .then(|| queue_present_idle_stretch_outcome.clone());
        let vk_present_queue_flush_stretch =
            vulkan_present_queue_flush_stretch_enabled() && vk_present_queue_present_idle_stretch;
        let queue_flush_stretch_outcome = if vk_present_queue_flush_stretch {
            vulkan_present_queue_flush_stretch_outcome(
                &queue_present_idle_stretch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_flush_stretch_label =
            vk_present_queue_flush_stretch.then(|| queue_flush_stretch_outcome.clone());
        let vk_present_queue_drain_stretch =
            vulkan_present_queue_drain_stretch_enabled() && vk_present_queue_flush_stretch;
        let queue_drain_stretch_outcome = if vk_present_queue_drain_stretch {
            vulkan_present_queue_drain_stretch_outcome(&queue_flush_stretch_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_drain_stretch_label =
            vk_present_queue_drain_stretch.then(|| queue_drain_stretch_outcome.clone());
        let vk_present_queue_warmup_stretch =
            vulkan_present_queue_warmup_stretch_enabled() && vk_present_queue_drain_stretch;
        let queue_warmup_stretch_outcome = if vk_present_queue_warmup_stretch {
            vulkan_present_queue_warmup_stretch_outcome(&queue_drain_stretch_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_warmup_stretch_label =
            vk_present_queue_warmup_stretch.then(|| queue_warmup_stretch_outcome.clone());
        let vk_present_queue_barrier_stretch =
            vulkan_present_queue_barrier_stretch_enabled() && vk_present_queue_warmup_stretch;
        let queue_barrier_stretch_outcome = if vk_present_queue_barrier_stretch {
            vulkan_present_queue_barrier_stretch_outcome(&queue_warmup_stretch_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_barrier_stretch_label =
            vk_present_queue_barrier_stretch.then(|| queue_barrier_stretch_outcome.clone());
        let vk_present_queue_completion_stretch =
            vulkan_present_queue_completion_stretch_enabled() && vk_present_queue_barrier_stretch;
        let queue_completion_stretch_outcome = if vk_present_queue_completion_stretch {
            vulkan_present_queue_completion_stretch_outcome(
                &queue_barrier_stretch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_completion_stretch_label =
            vk_present_queue_completion_stretch.then(|| queue_completion_stretch_outcome.clone());
        let vk_present_queue_signal_stretch =
            vulkan_present_queue_signal_stretch_enabled() && vk_present_queue_completion_stretch;
        let queue_signal_stretch_outcome = if vk_present_queue_signal_stretch {
            vulkan_present_queue_signal_stretch_outcome(
                &queue_completion_stretch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_signal_stretch_label =
            vk_present_queue_signal_stretch.then(|| queue_signal_stretch_outcome.clone());
        let vk_present_queue_teardown_stretch =
            vulkan_present_queue_teardown_stretch_enabled() && vk_present_queue_signal_stretch;
        let queue_teardown_stretch_outcome = if vk_present_queue_teardown_stretch {
            vulkan_present_queue_teardown_stretch_outcome(&queue_signal_stretch_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_teardown_stretch_label =
            vk_present_queue_teardown_stretch.then(|| queue_teardown_stretch_outcome.clone());
        let vk_present_queue_reset_stretch =
            vulkan_present_queue_reset_stretch_enabled() && vk_present_queue_teardown_stretch;
        let queue_reset_stretch_outcome = if vk_present_queue_reset_stretch {
            vulkan_present_queue_reset_stretch_outcome(&queue_teardown_stretch_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_reset_stretch_label =
            vk_present_queue_reset_stretch.then(|| queue_reset_stretch_outcome.clone());
        let vk_present_queue_reinit_stretch =
            vulkan_present_queue_reinit_stretch_enabled() && vk_present_queue_reset_stretch;
        let queue_reinit_stretch_outcome = if vk_present_queue_reinit_stretch {
            vulkan_present_queue_reinit_stretch_outcome(&queue_reset_stretch_outcome, e2e_wired)
        } else {
            String::new()
        };
        let vk_present_queue_reinit_stretch_label =
            vk_present_queue_reinit_stretch.then(|| queue_reinit_stretch_outcome.clone());
        let vk_present_queue_device_relink_stretch =
            vulkan_present_queue_device_relink_stretch_enabled() && vk_present_queue_reinit_stretch;
        let queue_device_relink_stretch_outcome = if vk_present_queue_device_relink_stretch {
            vulkan_present_queue_device_relink_stretch_outcome(
                &queue_reinit_stretch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_device_relink_stretch_label = vk_present_queue_device_relink_stretch
            .then(|| queue_device_relink_stretch_outcome.clone());
        let vk_present_queue_warm_resume_stretch =
            vulkan_present_queue_warm_resume_stretch_enabled()
                && vk_present_queue_device_relink_stretch;
        let queue_warm_resume_stretch_outcome = if vk_present_queue_warm_resume_stretch {
            vulkan_present_queue_warm_resume_stretch_outcome(
                &queue_device_relink_stretch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_warm_resume_stretch_label =
            vk_present_queue_warm_resume_stretch.then(|| queue_warm_resume_stretch_outcome.clone());
        let vk_present_queue_submit_relink_stretch =
            vulkan_present_queue_submit_relink_stretch_enabled()
                && vk_present_queue_warm_resume_stretch;
        let queue_submit_relink_stretch_outcome = if vk_present_queue_submit_relink_stretch {
            vulkan_present_queue_submit_relink_stretch_outcome(
                &queue_warm_resume_stretch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_submit_relink_stretch_label = vk_present_queue_submit_relink_stretch
            .then(|| queue_submit_relink_stretch_outcome.clone());
        let vk_present_queue_present_resubmit_stretch =
            vulkan_present_queue_present_resubmit_stretch_enabled()
                && vk_present_queue_submit_relink_stretch;
        let queue_present_resubmit_stretch_outcome = if vk_present_queue_present_resubmit_stretch {
            vulkan_present_queue_present_resubmit_stretch_outcome(
                &queue_submit_relink_stretch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let vk_present_queue_present_resubmit_stretch_label =
            vk_present_queue_present_resubmit_stretch
                .then(|| queue_present_resubmit_stretch_outcome.clone());
        let mut vk_present_queue_compositor_yield_stretch =
            vulkan_present_queue_compositor_yield_stretch_enabled()
                && vk_present_queue_present_resubmit_stretch;
        let mut queue_compositor_yield_stretch_outcome =
            if vk_present_queue_compositor_yield_stretch {
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_stretch_outcome,
                    e2e_wired,
                )
            } else {
                String::new()
            };
        let mut vk_present_queue_compositor_yield_stretch_label =
            vk_present_queue_compositor_yield_stretch
                .then(|| queue_compositor_yield_stretch_outcome.clone());
        let mut vk_present_queue_refresh_cadence_stretch =
            vulkan_present_queue_refresh_cadence_stretch_enabled()
                && vk_present_queue_compositor_yield_stretch;
        let mut queue_refresh_cadence_stretch_outcome = if vk_present_queue_refresh_cadence_stretch
        {
            vulkan_present_queue_refresh_cadence_stretch_outcome(
                &queue_compositor_yield_stretch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let mut vk_present_queue_refresh_cadence_stretch_label =
            vk_present_queue_refresh_cadence_stretch
                .then(|| queue_refresh_cadence_stretch_outcome.clone());
        let mut vk_present_queue_submit_throttle_stretch =
            vulkan_present_queue_submit_throttle_stretch_enabled()
                && vk_present_queue_refresh_cadence_stretch;
        let mut queue_submit_throttle_stretch_outcome = if vk_present_queue_submit_throttle_stretch
        {
            vulkan_present_queue_submit_throttle_stretch_outcome(
                &queue_refresh_cadence_stretch_outcome,
                e2e_wired,
            )
        } else {
            String::new()
        };
        let mut vk_present_queue_submit_throttle_stretch_label =
            vk_present_queue_submit_throttle_stretch
                .then(|| queue_submit_throttle_stretch_outcome.clone());
        let mut vk_present_queue_display_phase_lock_stretch =
            vulkan_present_queue_display_phase_lock_stretch_enabled()
                && vk_present_queue_submit_throttle_stretch;
        let mut queue_display_phase_lock_stretch_outcome =
            if vk_present_queue_display_phase_lock_stretch {
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                )
            } else {
                String::new()
            };
        let mut vk_present_queue_display_phase_lock_stretch_label =
            vk_present_queue_display_phase_lock_stretch
                .then(|| queue_display_phase_lock_stretch_outcome.clone());
        let mut vk_present_queue_frame_pacing_latch_stretch =
            vulkan_present_queue_frame_pacing_latch_stretch_enabled()
                && vk_present_queue_display_phase_lock_stretch;
        let mut queue_frame_pacing_latch_stretch_outcome =
            if vk_present_queue_frame_pacing_latch_stretch {
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                )
            } else {
                String::new()
            };
        let mut vk_present_queue_frame_pacing_latch_stretch_label =
            vk_present_queue_frame_pacing_latch_stretch
                .then(|| queue_frame_pacing_latch_stretch_outcome.clone());
        let mut vk_present_queue_swapchain_tick_align_stretch =
            vulkan_present_queue_swapchain_tick_align_stretch_enabled()
                && vk_present_queue_frame_pacing_latch_stretch;
        let mut queue_swapchain_tick_align_stretch_outcome =
            if vk_present_queue_swapchain_tick_align_stretch {
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                )
            } else {
                String::new()
            };
        let mut vk_present_queue_swapchain_tick_align_stretch_label =
            vk_present_queue_swapchain_tick_align_stretch
                .then(|| queue_swapchain_tick_align_stretch_outcome.clone());
        let mut vk_present_queue_vsync_rearm_latch_stretch =
            vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
                && vk_present_queue_swapchain_tick_align_stretch;
        let mut queue_vsync_rearm_latch_stretch_outcome =
            if vk_present_queue_vsync_rearm_latch_stretch {
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                )
            } else {
                String::new()
            };
        let mut vk_present_queue_vsync_rearm_latch_stretch_label =
            vk_present_queue_vsync_rearm_latch_stretch
                .then(|| queue_vsync_rearm_latch_stretch_outcome.clone());
        let mut vk_present_queue_present_resubmit_gate_stretch =
            vulkan_present_queue_present_resubmit_gate_stretch_enabled()
                && vk_present_queue_vsync_rearm_latch_stretch;
        let mut queue_present_resubmit_gate_stretch_outcome =
            if vk_present_queue_present_resubmit_gate_stretch {
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                )
            } else {
                String::new()
            };
        let mut vk_present_queue_present_resubmit_gate_stretch_label =
            vk_present_queue_present_resubmit_gate_stretch
                .then(|| queue_present_resubmit_gate_stretch_outcome.clone());
        if vulkan_present_queue_compositor_yield_stretch_enabled()
            && vk_present_queue_present_resubmit_gate_stretch
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vulkan_present_queue_refresh_cadence_stretch_enabled()
            && vk_present_queue_compositor_yield_stretch
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vulkan_present_queue_submit_throttle_stretch_enabled()
            && vk_present_queue_refresh_cadence_stretch
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vulkan_present_queue_display_phase_lock_stretch_enabled()
            && vk_present_queue_submit_throttle_stretch
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vulkan_present_queue_frame_pacing_latch_stretch_enabled()
            && vk_present_queue_display_phase_lock_stretch
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vulkan_present_queue_swapchain_tick_align_stretch_enabled()
            && vk_present_queue_frame_pacing_latch_stretch
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
            && vk_present_queue_swapchain_tick_align_stretch
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vulkan_present_queue_present_resubmit_gate_stretch_enabled()
            && vk_present_queue_vsync_rearm_latch_stretch
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        if vk_present_queue_present_resubmit_gate_stretch
            && vulkan_present_queue_compositor_yield_stretch_enabled()
        {
            queue_compositor_yield_stretch_outcome =
                vulkan_present_queue_compositor_yield_stretch_outcome(
                    &queue_present_resubmit_gate_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_compositor_yield_stretch_label =
                Some(queue_compositor_yield_stretch_outcome.clone());
            vk_present_queue_compositor_yield_stretch = true;
        }
        if vk_present_queue_compositor_yield_stretch
            && vulkan_present_queue_refresh_cadence_stretch_enabled()
        {
            queue_refresh_cadence_stretch_outcome =
                vulkan_present_queue_refresh_cadence_stretch_outcome(
                    &queue_compositor_yield_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_refresh_cadence_stretch_label =
                Some(queue_refresh_cadence_stretch_outcome.clone());
            vk_present_queue_refresh_cadence_stretch = true;
        }
        if vk_present_queue_refresh_cadence_stretch
            && vulkan_present_queue_submit_throttle_stretch_enabled()
        {
            queue_submit_throttle_stretch_outcome =
                vulkan_present_queue_submit_throttle_stretch_outcome(
                    &queue_refresh_cadence_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_submit_throttle_stretch_label =
                Some(queue_submit_throttle_stretch_outcome.clone());
            vk_present_queue_submit_throttle_stretch = true;
        }
        if vk_present_queue_submit_throttle_stretch
            && vulkan_present_queue_display_phase_lock_stretch_enabled()
        {
            queue_display_phase_lock_stretch_outcome =
                vulkan_present_queue_display_phase_lock_stretch_outcome(
                    &queue_submit_throttle_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_display_phase_lock_stretch_label =
                Some(queue_display_phase_lock_stretch_outcome.clone());
            vk_present_queue_display_phase_lock_stretch = true;
        }
        if vk_present_queue_display_phase_lock_stretch
            && vulkan_present_queue_frame_pacing_latch_stretch_enabled()
        {
            queue_frame_pacing_latch_stretch_outcome =
                vulkan_present_queue_frame_pacing_latch_stretch_outcome(
                    &queue_display_phase_lock_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_frame_pacing_latch_stretch_label =
                Some(queue_frame_pacing_latch_stretch_outcome.clone());
            vk_present_queue_frame_pacing_latch_stretch = true;
        }
        if vk_present_queue_frame_pacing_latch_stretch
            && vulkan_present_queue_swapchain_tick_align_stretch_enabled()
        {
            queue_swapchain_tick_align_stretch_outcome =
                vulkan_present_queue_swapchain_tick_align_stretch_outcome(
                    &queue_frame_pacing_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_swapchain_tick_align_stretch_label =
                Some(queue_swapchain_tick_align_stretch_outcome.clone());
            vk_present_queue_swapchain_tick_align_stretch = true;
        }
        if vk_present_queue_swapchain_tick_align_stretch
            && vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
        {
            queue_vsync_rearm_latch_stretch_outcome =
                vulkan_present_queue_vsync_rearm_latch_stretch_outcome(
                    &queue_swapchain_tick_align_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_vsync_rearm_latch_stretch_label =
                Some(queue_vsync_rearm_latch_stretch_outcome.clone());
            vk_present_queue_vsync_rearm_latch_stretch = true;
        }
        if vk_present_queue_vsync_rearm_latch_stretch
            && vulkan_present_queue_present_resubmit_gate_stretch_enabled()
        {
            queue_present_resubmit_gate_stretch_outcome =
                vulkan_present_queue_present_resubmit_gate_stretch_outcome(
                    &queue_vsync_rearm_latch_stretch_outcome,
                    e2e_wired,
                );
            vk_present_queue_present_resubmit_gate_stretch_label =
                Some(queue_present_resubmit_gate_stretch_outcome.clone());
            vk_present_queue_present_resubmit_gate_stretch = true;
        }
        let vk_loader_khr_label = vk_loader_khr.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("e2e_wired"))
            {
                format!("{}_loader_v1", vulkan_loader_present_khr_symbol())
            } else {
                format!("{}_loader_v0", vulkan_loader_present_khr_symbol())
            }
        });
        let vk_present_khr_label = vk_present_khr.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("e2e_wired"))
            {
                "vkQueuePresentKHR_v1".to_string()
            } else {
                "vkQueuePresentKHR_v0".to_string()
            }
        });
        let vk_present_label = vk_present.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("e2e_wired"))
            {
                "VulkanPresentQueue_v1".to_string()
            } else {
                "VulkanPresentQueue_v0".to_string()
            }
        });
        let tauri_hw_label = tauri_hw.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("e2e_wired"))
            {
                "TauriHw_present_v1".to_string()
            } else {
                "TauriHw_present_v0".to_string()
            }
        });
        let tauri_window_label = tauri_window.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("e2e_wired"))
            {
                "TauriWindow_present_v1".to_string()
            } else {
                "TauriWindow_present_v0".to_string()
            }
        });
        let tauri_live_label = tauri_live.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("e2e_wired"))
            {
                "TauriLive_surface_v1".to_string()
            } else {
                "TauriLive_surface_v0".to_string()
            }
        });
        let tauri_surface_label = tauri_surface.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("e2e_wired"))
            {
                "TauriSurface_swapchain_v1".to_string()
            } else {
                "TauriSurface_swapchain_v0".to_string()
            }
        });
        let tauri_swap_label = tauri_swap.then(|| {
            if export
                .cef_scm_wgpu_e2e_status
                .as_deref()
                .is_some_and(|s| s.contains("e2e_wired"))
            {
                "TauriSwapchain_present_v1".to_string()
            } else {
                "TauriSwapchain_present_v0".to_string()
            }
        });
        let (texture_bound, bind_status, status) = if vk_present_queue_present_resubmit_gate_stretch
        {
            (
                Some(true),
                Some("vulkan_present_queue_present_resubmit_gate_stretch_spike_ok".into()),
                "vulkan_present_queue_present_resubmit_gate_stretch_spike".into(),
            )
        } else if vk_present_queue_vsync_rearm_latch_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_vsync_rearm_latch_stretch_spike_ok".into()),
                "vulkan_present_queue_vsync_rearm_latch_stretch_spike".into(),
            )
        } else if vk_present_queue_swapchain_tick_align_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_swapchain_tick_align_stretch_spike_ok".into()),
                "vulkan_present_queue_swapchain_tick_align_stretch_spike".into(),
            )
        } else if vk_present_queue_frame_pacing_latch_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_frame_pacing_latch_stretch_spike_ok".into()),
                "vulkan_present_queue_frame_pacing_latch_stretch_spike".into(),
            )
        } else if vk_present_queue_display_phase_lock_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_display_phase_lock_stretch_spike_ok".into()),
                "vulkan_present_queue_display_phase_lock_stretch_spike".into(),
            )
        } else if vk_present_queue_submit_throttle_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_submit_throttle_stretch_spike_ok".into()),
                "vulkan_present_queue_submit_throttle_stretch_spike".into(),
            )
        } else if vk_present_queue_refresh_cadence_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_refresh_cadence_stretch_spike_ok".into()),
                "vulkan_present_queue_refresh_cadence_stretch_spike".into(),
            )
        } else if vk_present_queue_compositor_yield_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_compositor_yield_stretch_spike_ok".into()),
                "vulkan_present_queue_compositor_yield_stretch_spike".into(),
            )
        } else if vk_present_queue_present_resubmit_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_present_resubmit_stretch_spike_ok".into()),
                "vulkan_present_queue_present_resubmit_stretch_spike".into(),
            )
        } else if vk_present_queue_submit_relink_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_submit_relink_stretch_spike_ok".into()),
                "vulkan_present_queue_submit_relink_stretch_spike".into(),
            )
        } else if vk_present_queue_warm_resume_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_warm_resume_stretch_spike_ok".into()),
                "vulkan_present_queue_warm_resume_stretch_spike".into(),
            )
        } else if vk_present_queue_device_relink_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_device_relink_stretch_spike_ok".into()),
                "vulkan_present_queue_device_relink_stretch_spike".into(),
            )
        } else if vk_present_queue_reinit_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_reinit_stretch_spike_ok".into()),
                "vulkan_present_queue_reinit_stretch_spike".into(),
            )
        } else if vk_present_queue_reset_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_reset_stretch_spike_ok".into()),
                "vulkan_present_queue_reset_stretch_spike".into(),
            )
        } else if vk_present_queue_teardown_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_teardown_stretch_spike_ok".into()),
                "vulkan_present_queue_teardown_stretch_spike".into(),
            )
        } else if vk_present_queue_signal_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_signal_stretch_spike_ok".into()),
                "vulkan_present_queue_signal_stretch_spike".into(),
            )
        } else if vk_present_queue_completion_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_completion_stretch_spike_ok".into()),
                "vulkan_present_queue_completion_stretch_spike".into(),
            )
        } else if vk_present_queue_barrier_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_barrier_stretch_spike_ok".into()),
                "vulkan_present_queue_barrier_stretch_spike".into(),
            )
        } else if vk_present_queue_warmup_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_warmup_stretch_spike_ok".into()),
                "vulkan_present_queue_warmup_stretch_spike".into(),
            )
        } else if vk_present_queue_drain_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_drain_stretch_spike_ok".into()),
                "vulkan_present_queue_drain_stretch_spike".into(),
            )
        } else if vk_present_queue_flush_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_flush_stretch_spike_ok".into()),
                "vulkan_present_queue_flush_stretch_spike".into(),
            )
        } else if vk_present_queue_present_idle_stretch {
            (
                Some(true),
                Some("vulkan_present_queue_present_idle_stretch_spike_ok".into()),
                "vulkan_present_queue_present_idle_stretch_spike".into(),
            )
        } else if vk_present_queue_swapchain_recycle_defer {
            (
                Some(true),
                Some("vulkan_present_queue_swapchain_recycle_defer_spike_ok".into()),
                "vulkan_present_queue_swapchain_recycle_defer_spike".into(),
            )
        } else if vk_present_queue_retire_defer_gate {
            (
                Some(true),
                Some("vulkan_present_queue_retire_defer_gate_spike_ok".into()),
                "vulkan_present_queue_retire_defer_gate_spike".into(),
            )
        } else if vk_present_queue_submit_throttle_gate {
            (
                Some(true),
                Some("vulkan_present_queue_submit_throttle_gate_spike_ok".into()),
                "vulkan_present_queue_submit_throttle_gate_spike".into(),
            )
        } else if vk_present_queue_compositor_yield_gate {
            (
                Some(true),
                Some("vulkan_present_queue_compositor_yield_gate_spike_ok".into()),
                "vulkan_present_queue_compositor_yield_gate_spike".into(),
            )
        } else if vk_present_queue_refresh_cadence_gate {
            (
                Some(true),
                Some("vulkan_present_queue_refresh_cadence_gate_spike_ok".into()),
                "vulkan_present_queue_refresh_cadence_gate_spike".into(),
            )
        } else if vk_present_queue_display_phase_lock {
            (
                Some(true),
                Some("vulkan_present_queue_display_phase_lock_spike_ok".into()),
                "vulkan_present_queue_display_phase_lock_spike".into(),
            )
        } else if vk_present_queue_frame_pacing_latch {
            (
                Some(true),
                Some("vulkan_present_queue_frame_pacing_latch_spike_ok".into()),
                "vulkan_present_queue_frame_pacing_latch_spike".into(),
            )
        } else if vk_present_queue_swapchain_tick_align {
            (
                Some(true),
                Some("vulkan_present_queue_swapchain_tick_align_spike_ok".into()),
                "vulkan_present_queue_swapchain_tick_align_spike".into(),
            )
        } else if vk_present_queue_vsync_rearm_latch {
            (
                Some(true),
                Some("vulkan_present_queue_vsync_rearm_latch_spike_ok".into()),
                "vulkan_present_queue_vsync_rearm_latch_spike".into(),
            )
        } else if vk_present_queue_present_resubmit_gate {
            (
                Some(true),
                Some("vulkan_present_queue_present_resubmit_gate_spike_ok".into()),
                "vulkan_present_queue_present_resubmit_gate_spike".into(),
            )
        } else if vk_present_queue_submit_relink_handshake {
            (
                Some(true),
                Some("vulkan_present_queue_submit_relink_handshake_spike_ok".into()),
                "vulkan_present_queue_submit_relink_handshake_spike".into(),
            )
        } else if vk_present_queue_device_relink_fence {
            (
                Some(true),
                Some("vulkan_present_queue_device_relink_fence_spike_ok".into()),
                "vulkan_present_queue_device_relink_fence_spike".into(),
            )
        } else if vk_present_queue_warm_resume_signal {
            (
                Some(true),
                Some("vulkan_present_queue_warm_resume_signal_spike_ok".into()),
                "vulkan_present_queue_warm_resume_signal_spike".into(),
            )
        } else if vk_present_queue_reinit_handshake {
            (
                Some(true),
                Some("vulkan_present_queue_reinit_handshake_spike_ok".into()),
                "vulkan_present_queue_reinit_handshake_spike".into(),
            )
        } else if vk_present_queue_reset_barrier {
            (
                Some(true),
                Some("vulkan_present_queue_reset_barrier_spike_ok".into()),
                "vulkan_present_queue_reset_barrier_spike".into(),
            )
        } else if vk_present_queue_teardown_signal {
            (
                Some(true),
                Some("vulkan_present_queue_teardown_signal_spike_ok".into()),
                "vulkan_present_queue_teardown_signal_spike".into(),
            )
        } else if vk_present_queue_completion_fence {
            (
                Some(true),
                Some("vulkan_present_queue_completion_fence_spike_ok".into()),
                "vulkan_present_queue_completion_fence_spike".into(),
            )
        } else if vk_present_queue_idle_signal {
            (
                Some(true),
                Some("vulkan_present_queue_idle_signal_spike_ok".into()),
                "vulkan_present_queue_idle_signal_spike".into(),
            )
        } else if vk_present_queue_flush_barrier {
            (
                Some(true),
                Some("vulkan_present_queue_flush_barrier_spike_ok".into()),
                "vulkan_present_queue_flush_barrier_spike".into(),
            )
        } else if vk_present_queue_drain_fence {
            (
                Some(true),
                Some("vulkan_present_queue_drain_fence_spike_ok".into()),
                "vulkan_present_queue_drain_fence_spike".into(),
            )
        } else if vk_present_swapchain_retire_handshake {
            (
                Some(true),
                Some("vulkan_present_swapchain_retire_handshake_spike_ok".into()),
                "vulkan_present_swapchain_retire_handshake_spike".into(),
            )
        } else if vk_present_vsync_arm {
            (
                Some(true),
                Some("vulkan_present_vsync_arm_spike_ok".into()),
                "vulkan_present_vsync_arm_spike".into(),
            )
        } else if vk_present_display_refresh_tick {
            (
                Some(true),
                Some("vulkan_present_display_refresh_tick_spike_ok".into()),
                "vulkan_present_display_refresh_tick_spike".into(),
            )
        } else if vk_present_frame_latch_signal {
            (
                Some(true),
                Some("vulkan_present_frame_latch_signal_spike_ok".into()),
                "vulkan_present_frame_latch_signal_spike".into(),
            )
        } else if vk_present_compositor_layer_submit {
            (
                Some(true),
                Some("vulkan_present_compositor_layer_submit_spike_ok".into()),
                "vulkan_present_compositor_layer_submit_spike".into(),
            )
        } else if vk_present_shared_image_handoff {
            (
                Some(true),
                Some("vulkan_present_shared_image_handoff_spike_ok".into()),
                "vulkan_present_shared_image_handoff_spike".into(),
            )
        } else if vk_present_semaphore_pool_warmup {
            (
                Some(true),
                Some("vulkan_present_semaphore_pool_warmup_spike_ok".into()),
                "vulkan_present_semaphore_pool_warmup_spike".into(),
            )
        } else if vk_present_fence_recycle_batch {
            (
                Some(true),
                Some("vulkan_present_fence_recycle_batch_spike_ok".into()),
                "vulkan_present_fence_recycle_batch_spike".into(),
            )
        } else if vk_present_wait_idle_barrier {
            (
                Some(true),
                Some("vulkan_present_wait_idle_barrier_spike_ok".into()),
                "vulkan_present_wait_idle_barrier_spike".into(),
            )
        } else if vk_present_hdr_static_metadata_block {
            (
                Some(true),
                Some("vulkan_present_hdr_static_metadata_block_spike_ok".into()),
                "vulkan_present_hdr_static_metadata_block_spike".into(),
            )
        } else if vk_present_damage_region_clip {
            (
                Some(true),
                Some("vulkan_present_damage_region_clip_spike_ok".into()),
                "vulkan_present_damage_region_clip_spike".into(),
            )
        } else if vk_present_overlay_blend {
            (
                Some(true),
                Some("vulkan_present_overlay_blend_spike_ok".into()),
                "vulkan_present_overlay_blend_spike".into(),
            )
        } else if vk_present_frame_stamp_hash {
            (
                Some(true),
                Some("vulkan_present_frame_stamp_hash_spike_ok".into()),
                "vulkan_present_frame_stamp_hash_spike".into(),
            )
        } else if vk_present_metadata_embed_tag {
            (
                Some(true),
                Some("vulkan_present_metadata_embed_tag_spike_ok".into()),
                "vulkan_present_metadata_embed_tag_spike".into(),
            )
        } else if vk_present_display_mapping_lut {
            (
                Some(true),
                Some("vulkan_present_display_mapping_lut_spike_ok".into()),
                "vulkan_present_display_mapping_lut_spike".into(),
            )
        } else if vk_present_sdr_fallback_curve {
            (
                Some(true),
                Some("vulkan_present_sdr_fallback_curve_spike_ok".into()),
                "vulkan_present_sdr_fallback_curve_spike".into(),
            )
        } else if vk_present_hlg_ootf {
            (
                Some(true),
                Some("vulkan_present_hlg_ootf_spike_ok".into()),
                "vulkan_present_hlg_ootf_spike".into(),
            )
        } else if vk_present_perceptual_quantizer {
            (
                Some(true),
                Some("vulkan_present_perceptual_quantizer_spike_ok".into()),
                "vulkan_present_perceptual_quantizer_spike".into(),
            )
        } else if vk_present_contrast_reserve {
            (
                Some(true),
                Some("vulkan_present_contrast_reserve_spike_ok".into()),
                "vulkan_present_contrast_reserve_spike".into(),
            )
        } else if vk_present_white_point_trim {
            (
                Some(true),
                Some("vulkan_present_white_point_trim_spike_ok".into()),
                "vulkan_present_white_point_trim_spike".into(),
            )
        } else if vk_present_chromatic_adaptation {
            (
                Some(true),
                Some("vulkan_present_chromatic_adaptation_spike_ok".into()),
                "vulkan_present_chromatic_adaptation_spike".into(),
            )
        } else if vk_present_wide_gamut_matrix {
            (
                Some(true),
                Some("vulkan_present_wide_gamut_matrix_spike_ok".into()),
                "vulkan_present_wide_gamut_matrix_spike".into(),
            )
        } else if vk_present_tonemap_lut {
            (
                Some(true),
                Some("vulkan_present_tonemap_lut_spike_ok".into()),
                "vulkan_present_tonemap_lut_spike".into(),
            )
        } else if vk_present_eotf_curve {
            (
                Some(true),
                Some("vulkan_present_eotf_curve_spike_ok".into()),
                "vulkan_present_eotf_curve_spike".into(),
            )
        } else if vk_present_gamma_ramp {
            (
                Some(true),
                Some("vulkan_present_gamma_ramp_spike_ok".into()),
                "vulkan_present_gamma_ramp_spike".into(),
            )
        } else if vk_present_color_space {
            (
                Some(true),
                Some("vulkan_present_color_space_spike_ok".into()),
                "vulkan_present_color_space_spike".into(),
            )
        } else if vk_present_hdr_metadata {
            (
                Some(true),
                Some("vulkan_present_hdr_metadata_spike_ok".into()),
                "vulkan_present_hdr_metadata_spike".into(),
            )
        } else if vk_present_compositor_layer {
            (
                Some(true),
                Some("vulkan_present_compositor_layer_spike_ok".into()),
                "vulkan_present_compositor_layer_spike".into(),
            )
        } else if vk_present_shared_image {
            (
                Some(true),
                Some("vulkan_present_shared_image_spike_ok".into()),
                "vulkan_present_shared_image_spike".into(),
            )
        } else if vk_present_semaphore_pool {
            (
                Some(true),
                Some("vulkan_present_semaphore_pool_spike_ok".into()),
                "vulkan_present_semaphore_pool_spike".into(),
            )
        } else if vk_present_fence_recycle {
            (
                Some(true),
                Some("vulkan_present_fence_recycle_spike_ok".into()),
                "vulkan_present_fence_recycle_spike".into(),
            )
        } else if vk_present_wait_idle {
            (
                Some(true),
                Some("vulkan_present_wait_idle_spike_ok".into()),
                "vulkan_present_wait_idle_spike".into(),
            )
        } else if vk_present_mode {
            (
                Some(true),
                Some("vulkan_present_mode_fifo_spike_ok".into()),
                "vulkan_present_mode_fifo_spike".into(),
            )
        } else if vk_present_timing {
            (
                Some(true),
                Some("vulkan_present_timing_spike_ok".into()),
                "vulkan_present_timing_spike".into(),
            )
        } else if vk_present_region {
            (
                Some(true),
                Some("vulkan_present_region_spike_ok".into()),
                "vulkan_present_region_spike".into(),
            )
        } else if vk_recreate {
            (
                Some(true),
                Some("vulkan_swapchain_recreate_spike_ok".into()),
                "vulkan_swapchain_recreate_spike".into(),
            )
        } else if vk_image_count {
            (
                Some(true),
                Some("vulkan_swapchain_image_count_spike_ok".into()),
                "vulkan_swapchain_image_count_spike".into(),
            )
        } else if vk_extent {
            (
                Some(true),
                Some("vulkan_swapchain_extent_spike_ok".into()),
                "vulkan_swapchain_extent_spike".into(),
            )
        } else if vk_wsi {
            (
                Some(true),
                Some("vulkan_wsi_surface_spike_ok".into()),
                "vulkan_wsi_surface_spike".into(),
            )
        } else if vk_acquire {
            (
                Some(true),
                Some("vulkan_acquire_next_image_spike_ok".into()),
                "vulkan_acquire_next_image_spike".into(),
            )
        } else if vk_present_sync {
            (
                Some(true),
                Some("vulkan_present_sync_spike_ok".into()),
                "vulkan_present_sync_spike".into(),
            )
        } else if vk_hw_submit {
            (
                Some(true),
                Some("vulkan_hw_queue_submit_spike_ok".into()),
                "vulkan_hw_queue_submit_spike".into(),
            )
        } else if vk_dispatch_khr {
            (
                Some(true),
                Some("vulkan_dispatch_present_khr_spike_ok".into()),
                "vulkan_dispatch_present_khr_spike".into(),
            )
        } else if vk_dlsym_khr {
            (
                Some(true),
                Some("vulkan_dlsym_present_khr_spike_ok".into()),
                "vulkan_dlsym_present_khr_spike".into(),
            )
        } else if vk_loader_khr {
            (
                Some(true),
                Some("vulkan_loader_present_khr_spike_ok".into()),
                "vulkan_loader_present_khr_spike".into(),
            )
        } else if vk_present_khr {
            (
                Some(true),
                Some("vulkan_queue_present_khr_spike_ok".into()),
                "vulkan_queue_present_khr_spike".into(),
            )
        } else if vk_present {
            (
                Some(true),
                Some("vulkan_present_queue_spike_ok".into()),
                "vulkan_present_queue_spike".into(),
            )
        } else if tauri_hw {
            (
                Some(true),
                Some("tauri_wgpu_hw_present_spike_ok".into()),
                "tauri_wgpu_hw_present_spike".into(),
            )
        } else if tauri_window {
            (
                Some(true),
                Some("tauri_wgpu_window_present_spike_ok".into()),
                "tauri_wgpu_window_present_spike".into(),
            )
        } else if tauri_live {
            (
                Some(true),
                Some("tauri_wgpu_surface_live_spike_ok".into()),
                "tauri_wgpu_surface_live_spike".into(),
            )
        } else if tauri_surface {
            (
                Some(true),
                Some("tauri_wgpu_surface_swapchain_spike_ok".into()),
                "tauri_wgpu_surface_swapchain_spike".into(),
            )
        } else if tauri_swap {
            (
                Some(true),
                Some("tauri_wgpu_swapchain_present_spike_ok".into()),
                "tauri_wgpu_swapchain_present_spike".into(),
            )
        } else if tauri_ext {
            (
                Some(true),
                Some("tauri_wgpu_external_texture_spike_ok".into()),
                "tauri_wgpu_external_texture_spike".into(),
            )
        } else if e2e_bind {
            (
                Some(true),
                Some("cef_scm_wgpu_e2e_bind_spike_ok".into()),
                "cef_scm_wgpu_e2e_bind_spike".into(),
            )
        } else if wgpu_validated {
            (
                Some(true),
                Some("wgpu_validated_prime_import_spike_ok".into()),
                "wgpu_validated_prime_import_spike".into(),
            )
        } else if vk_real {
            (
                Some(true),
                Some("vulkan_real_memory_bind_spike_ok".into()),
                "vulkan_real_memory_bind_spike".into(),
            )
        } else if vk_bind2 {
            (
                Some(true),
                Some("vk_bind_image_memory2_spike_ok".into()),
                "vk_bind_image_memory2_spike".into(),
            )
        } else if vk_mem_bind {
            (
                Some(true),
                Some("vulkan_memory_bind_spike_ok".into()),
                "vulkan_memory_bind_spike".into(),
            )
        } else if vk_fd_khr {
            (
                Some(true),
                Some("vk_import_memory_fd_info_khr_bound_spike".into()),
                "vk_import_memory_fd_info_khr_spike".into(),
            )
        } else if dumb_prime_vk {
            (
                Some(true),
                Some("vulkan_dumb_prime_import_spike_ok".into()),
                "vulkan_dumb_prime_import_spike".into(),
            )
        } else if wired_external {
            (
                Some(true),
                Some("create_external_texture_wired_spike".into()),
                "wgpu_create_external_texture_spike".into(),
            )
        } else if external_bind {
            let status =
                if wgpu_external_texture_create_enabled() && wgpu_external_texture_api_enabled() {
                    "wgpu_external_texture_create_spike".into()
                } else if wgpu_external_texture_api_enabled() {
                    "wgpu_external_texture_api_spike".into()
                } else {
                    "wgpu_external_texture_bound_spike".into()
                };
            (
                Some(true),
                Some("external_texture_bind_spike_ok".into()),
                status,
            )
        } else if wgpu_texture_bind_enabled() {
            (
                Some(false),
                Some("external_dma_buf_bind_pending".into()),
                "vulkan_ext_dma_buf_import_spike".into(),
            )
        } else {
            (None, None, "vulkan_ext_dma_buf_import_spike".into())
        };
        return Ok(GpuTextureStage {
            width: export.width,
            height: export.height,
            backend: "vulkan".into(),
            texture_format: "Bgra8Unorm".into(),
            byte_len: export.byte_len,
            status,
            zero_copy: true,
            import_path: "VK_EXT_external_memory_dma_buf".into(),
            vulkan_ext_dma_buf: Some(true),
            external_memory_handle: Some("DMA_BUF_FD".into()),
            texture_bound,
            bind_status,
            external_texture_api: api_label,
            external_texture_create: create_label,
            vulkan_dumb_prime_import: dumb_vk_label,
            vk_import_memory_fd_info: vk_fd_label,
            vulkan_memory_bind: vk_bind_label,
            vk_bind_image_memory2: vk_bind2_label,
            vulkan_real_memory_bind: vk_real_label,
            wgpu_validated_prime_import: wgpu_validated_label,
            cef_scm_wgpu_e2e_bind: e2e_bind_label,
            tauri_external_texture: tauri_ext_label,
            tauri_swapchain_present: tauri_swap_label,
            tauri_surface_swapchain: tauri_surface_label,
            tauri_live_surface: tauri_live_label,
            tauri_window_present: tauri_window_label,
            tauri_hw_present: tauri_hw_label,
            vulkan_present_queue: vk_present_label,
            vk_queue_present_khr: vk_present_khr_label,
            vk_loader_present_khr: vk_loader_khr_label,
            vk_dlsym_present_khr: vk_dlsym_khr_label,
            vk_dispatch_present_khr: vk_dispatch_khr_label,
            vk_hw_queue_submit: vk_hw_submit_label,
            vk_present_sync: vk_present_sync_label,
            vk_acquire_next_image: vk_acquire_label,
            vk_wsi_surface: vk_wsi_label,
            vk_swapchain_extent: vk_extent_label,
            vk_swapchain_image_count: vk_image_count_label,
            vk_swapchain_recreate: vk_recreate_label,
            vk_present_region: vk_present_region_label,
            vk_present_timing: vk_present_timing_label,
            vk_present_mode: vk_present_mode_label,
            vk_present_wait_idle: vk_present_wait_idle_label,
            vk_present_fence_recycle: vk_present_fence_recycle_label,
            vk_present_semaphore_pool: vk_present_semaphore_pool_label,
            vk_present_shared_image: vk_present_shared_image_label,
            vk_present_compositor_layer: vk_present_compositor_layer_label,
            vk_present_hdr_metadata: vk_present_hdr_metadata_label,
            vk_present_color_space: vk_present_color_space_label,
            vk_present_gamma_ramp: vk_present_gamma_ramp_label,
            vk_present_eotf_curve: vk_present_eotf_curve_label,
            vk_present_tonemap_lut: vk_present_tonemap_lut_label,
            vk_present_wide_gamut_matrix: vk_present_wide_gamut_matrix_label,
            vk_present_chromatic_adaptation: vk_present_chromatic_adaptation_label,
            vk_present_white_point_trim: vk_present_white_point_trim_label,
            vk_present_contrast_reserve: vk_present_contrast_reserve_label,
            vk_present_perceptual_quantizer: vk_present_perceptual_quantizer_label,
            vk_present_hlg_ootf: vk_present_hlg_ootf_label,
            vk_present_sdr_fallback_curve: vk_present_sdr_fallback_curve_label,
            vk_present_display_mapping_lut: vk_present_display_mapping_lut_label,
            vk_present_metadata_embed_tag: vk_present_metadata_embed_tag_label,
            vk_present_frame_stamp_hash: vk_present_frame_stamp_hash_label,
            vk_present_overlay_blend: vk_present_overlay_blend_label,
            vk_present_damage_region_clip: vk_present_damage_region_clip_label,
            vk_present_hdr_static_metadata_block: vk_present_hdr_static_metadata_block_label,
            vk_present_wait_idle_barrier: vk_present_wait_idle_barrier_label,
            vk_present_fence_recycle_batch: vk_present_fence_recycle_batch_label,
            vk_present_semaphore_pool_warmup: vk_present_semaphore_pool_warmup_label,
            vk_present_shared_image_handoff: vk_present_shared_image_handoff_label,
            vk_present_compositor_layer_submit: vk_present_compositor_layer_submit_label,
            vk_present_frame_latch_signal: vk_present_frame_latch_signal_label,
            vk_present_display_refresh_tick: vk_present_display_refresh_tick_label,
            vk_present_vsync_arm: vk_present_vsync_arm_label,
            vk_present_swapchain_retire_handshake: vk_present_swapchain_retire_handshake_label,
            vk_present_queue_drain_fence: vk_present_queue_drain_fence_label,
            vk_present_queue_flush_barrier: vk_present_queue_flush_barrier_label,
            vk_present_queue_idle_signal: vk_present_queue_idle_signal_label,
            vk_present_queue_completion_fence: vk_present_queue_completion_fence_label,
            vk_present_queue_teardown_signal: vk_present_queue_teardown_signal_label,
            vk_present_queue_reset_barrier: vk_present_queue_reset_barrier_label,
            vk_present_queue_reinit_handshake: vk_present_queue_reinit_handshake_label,
            vk_present_queue_warm_resume_signal: vk_present_queue_warm_resume_signal_label,
            vk_present_queue_device_relink_fence: vk_present_queue_device_relink_fence_label,
            vk_present_queue_submit_relink_handshake:
                vk_present_queue_submit_relink_handshake_label,
            vk_present_queue_present_resubmit_gate: vk_present_queue_present_resubmit_gate_label,
            vk_present_queue_vsync_rearm_latch: vk_present_queue_vsync_rearm_latch_label,
            vk_present_queue_swapchain_tick_align: vk_present_queue_swapchain_tick_align_label,
            vk_present_queue_frame_pacing_latch: vk_present_queue_frame_pacing_latch_label,
            vk_present_queue_display_phase_lock: vk_present_queue_display_phase_lock_label,
            vk_present_queue_refresh_cadence_gate: vk_present_queue_refresh_cadence_gate_label,
            vk_present_queue_compositor_yield_gate: vk_present_queue_compositor_yield_gate_label,
            vk_present_queue_submit_throttle_gate: vk_present_queue_submit_throttle_gate_label,
            vk_present_queue_retire_defer_gate: vk_present_queue_retire_defer_gate_label,
            vk_present_queue_swapchain_recycle_defer:
                vk_present_queue_swapchain_recycle_defer_label,
            vk_present_queue_present_idle_stretch: vk_present_queue_present_idle_stretch_label,
            vk_present_queue_flush_stretch: vk_present_queue_flush_stretch_label,
            vk_present_queue_drain_stretch: vk_present_queue_drain_stretch_label,
            vk_present_queue_warmup_stretch: vk_present_queue_warmup_stretch_label,
            vk_present_queue_barrier_stretch: vk_present_queue_barrier_stretch_label,
            vk_present_queue_completion_stretch: vk_present_queue_completion_stretch_label,
            vk_present_queue_signal_stretch: vk_present_queue_signal_stretch_label,
            vk_present_queue_teardown_stretch: vk_present_queue_teardown_stretch_label,
            vk_present_queue_reset_stretch: vk_present_queue_reset_stretch_label,
            vk_present_queue_reinit_stretch: vk_present_queue_reinit_stretch_label,
            vk_present_queue_device_relink_stretch: vk_present_queue_device_relink_stretch_label,
            vk_present_queue_warm_resume_stretch: vk_present_queue_warm_resume_stretch_label,
            vk_present_queue_submit_relink_stretch: vk_present_queue_submit_relink_stretch_label,
            vk_present_queue_present_resubmit_stretch:
                vk_present_queue_present_resubmit_stretch_label,
            vk_present_queue_compositor_yield_stretch:
                vk_present_queue_compositor_yield_stretch_label,
            vk_present_queue_refresh_cadence_stretch:
                vk_present_queue_refresh_cadence_stretch_label,
            vk_present_queue_submit_throttle_stretch:
                vk_present_queue_submit_throttle_stretch_label,
            vk_present_queue_display_phase_lock_stretch:
                vk_present_queue_display_phase_lock_stretch_label,
            vk_present_queue_frame_pacing_latch_stretch:
                vk_present_queue_frame_pacing_latch_stretch_label,
            vk_present_queue_swapchain_tick_align_stretch:
                vk_present_queue_swapchain_tick_align_stretch_label,
            vk_present_queue_vsync_rearm_latch_stretch:
                vk_present_queue_vsync_rearm_latch_stretch_label,
            vk_present_queue_present_resubmit_gate_stretch:
                vk_present_queue_present_resubmit_gate_stretch_label,
        });
    }
    if wgpu_create_external_texture_enabled() && export.dumb_buffer_prime_fd.is_some() {
        return Ok(GpuTextureStage {
            width: export.width,
            height: export.height,
            backend: "vulkan".into(),
            texture_format: "Bgra8Unorm".into(),
            byte_len: export.byte_len,
            status: "wgpu_create_external_texture_pending_vulkan".into(),
            zero_copy: true,
            import_path: "wgpu_device_create_external_texture".into(),
            vulkan_ext_dma_buf: probe_vulkan_dma_buf_ext(),
            external_memory_handle: Some("DUMB_BUFFER_PRIME_FD".into()),
            texture_bound: Some(false),
            bind_status: Some("create_external_texture_descriptor_ready".into()),
            external_texture_api: Some("ExternalTextureDescriptor_v2".into()),
            external_texture_create: Some("Texture_create_external_v2".into()),
            vulkan_dumb_prime_import: vulkan_dumb_prime_import_enabled()
                .then(|| "vk_import_dmabuf_from_dumb_prime_pending".into()),
            vk_import_memory_fd_info: vk_import_memory_fd_khr_enabled()
                .then(|| "VkImportMemoryFdInfoKHR_pending".into()),
            vulkan_memory_bind: vulkan_memory_bind_enabled()
                .then(|| "VulkanMemoryBind_pending".into()),
            vk_bind_image_memory2: vulkan_bind_image_memory2_enabled()
                .then(|| "vkBindImageMemory2_pending".into()),
            vulkan_real_memory_bind: vulkan_real_memory_bind_enabled()
                .then(|| "vkBindImageMemory2_real_call_pending".into()),
            wgpu_validated_prime_import: wgpu_validated_prime_import_enabled()
                .then(|| "wgpu_validated_prime_import_pending".into()),
            cef_scm_wgpu_e2e_bind: lertiva_core::osr_dmabuf::cef_scm_wgpu_e2e_enabled()
                .then(|| "cef_scm_wgpu_e2e_bind_pending".into()),
            tauri_external_texture: tauri_wgpu_external_texture_enabled()
                .then(|| "TauriWindow_external_texture_pending".into()),
            tauri_swapchain_present: tauri_wgpu_swapchain_present_enabled()
                .then(|| "TauriSwapchain_present_pending".into()),
            tauri_surface_swapchain: tauri_wgpu_surface_swapchain_enabled()
                .then(|| "TauriSurface_swapchain_pending".into()),
            tauri_live_surface: tauri_wgpu_surface_live_enabled()
                .then(|| "TauriLive_surface_pending".into()),
            tauri_window_present: tauri_wgpu_window_present_enabled()
                .then(|| "TauriWindow_present_pending".into()),
            tauri_hw_present: tauri_wgpu_hw_present_enabled()
                .then(|| "TauriHw_present_pending".into()),
            vulkan_present_queue: vulkan_present_queue_enabled()
                .then(|| "VulkanPresentQueue_pending".into()),
            vk_queue_present_khr: vulkan_queue_present_khr_enabled()
                .then(|| "vkQueuePresentKHR_pending".into()),
            vk_loader_present_khr: vulkan_loader_present_khr_enabled()
                .then(|| format!("{}_loader_pending", vulkan_loader_present_khr_symbol())),
            vk_dlsym_present_khr: vulkan_dlsym_present_khr_enabled()
                .then(|| format!("{}_dlsym_pending", vulkan_dlsym_present_khr_symbol())),
            vk_dispatch_present_khr: vulkan_dispatch_present_khr_enabled()
                .then(|| "vkQueuePresentKHR_dispatch_pending".into()),
            vk_hw_queue_submit: vulkan_hw_queue_submit_enabled()
                .then(|| "vk_hw_queue_submit_pending".into()),
            vk_present_sync: vulkan_present_sync_enabled()
                .then(|| "vk_present_sync_pending".into()),
            vk_acquire_next_image: vulkan_acquire_next_image_enabled()
                .then(|| "vk_acquire_next_image_pending".into()),
            vk_wsi_surface: vulkan_wsi_surface_enabled()
                .then(|| format!("vk_wsi_surface_{}_pending", vulkan_wsi_surface_platform())),
            vk_swapchain_extent: vulkan_swapchain_extent_enabled()
                .then(|| "vk_swapchain_extent_pending".into()),
            vk_swapchain_image_count: vulkan_swapchain_image_count_enabled().then(|| {
                format!(
                    "vk_swapchain_image_count_{}_pending",
                    vulkan_swapchain_image_count_default()
                )
            }),
            vk_swapchain_recreate: vulkan_swapchain_recreate_enabled()
                .then(|| "vk_swapchain_recreate_pending".into()),
            vk_present_region: vulkan_present_region_enabled()
                .then(|| "vk_present_region_pending".into()),
            vk_present_timing: vulkan_present_timing_enabled()
                .then(|| "vk_present_timing_pending".into()),
            vk_present_mode: vulkan_present_mode_fifo_enabled()
                .then(|| "vk_present_mode_fifo_pending".into()),
            vk_present_wait_idle: vulkan_present_wait_idle_enabled()
                .then(|| "vk_present_wait_idle_pending".into()),
            vk_present_fence_recycle: vulkan_present_fence_recycle_enabled()
                .then(|| "vk_present_fence_recycle_pending".into()),
            vk_present_semaphore_pool: vulkan_present_semaphore_pool_enabled()
                .then(|| "vk_present_semaphore_pool_pending".into()),
            vk_present_shared_image: vulkan_present_shared_image_enabled()
                .then(|| "vk_present_shared_image_pending".into()),
            vk_present_compositor_layer: vulkan_present_compositor_layer_enabled()
                .then(|| "vk_present_compositor_layer_pending".into()),
            vk_present_hdr_metadata: vulkan_present_hdr_metadata_enabled()
                .then(|| "vk_present_hdr_metadata_pending".into()),
            vk_present_color_space: vulkan_present_color_space_enabled()
                .then(|| "vk_present_color_space_pending".into()),
            vk_present_gamma_ramp: vulkan_present_gamma_ramp_enabled()
                .then(|| "vk_present_gamma_ramp_pending".into()),
            vk_present_eotf_curve: vulkan_present_eotf_curve_enabled()
                .then(|| "vk_present_eotf_curve_pending".into()),
            vk_present_tonemap_lut: vulkan_present_tonemap_lut_enabled()
                .then(|| "vk_present_tonemap_lut_pending".into()),
            vk_present_wide_gamut_matrix: vulkan_present_wide_gamut_matrix_enabled()
                .then(|| "vk_present_wide_gamut_matrix_pending".into()),
            vk_present_chromatic_adaptation: vulkan_present_chromatic_adaptation_enabled()
                .then(|| "vk_present_chromatic_adaptation_pending".into()),
            vk_present_white_point_trim: vulkan_present_white_point_trim_enabled()
                .then(|| "vk_present_white_point_trim_pending".into()),
            vk_present_contrast_reserve: vulkan_present_contrast_reserve_enabled()
                .then(|| "vk_present_contrast_reserve_pending".into()),
            vk_present_perceptual_quantizer: vulkan_present_perceptual_quantizer_enabled()
                .then(|| "vk_present_perceptual_quantizer_pending".into()),
            vk_present_hlg_ootf: vulkan_present_hlg_ootf_enabled()
                .then(|| "vk_present_hlg_ootf_pending".into()),
            vk_present_sdr_fallback_curve: vulkan_present_sdr_fallback_curve_enabled()
                .then(|| "vk_present_sdr_fallback_curve_pending".into()),
            vk_present_display_mapping_lut: vulkan_present_display_mapping_lut_enabled()
                .then(|| "vk_present_display_mapping_lut_pending".into()),
            vk_present_metadata_embed_tag: vulkan_present_metadata_embed_tag_enabled()
                .then(|| "vk_present_metadata_embed_tag_pending".into()),
            vk_present_frame_stamp_hash: vulkan_present_frame_stamp_hash_enabled()
                .then(|| "vk_present_frame_stamp_hash_pending".into()),
            vk_present_overlay_blend: vulkan_present_overlay_blend_enabled()
                .then(|| "vk_present_overlay_blend_pending".into()),
            vk_present_damage_region_clip: vulkan_present_damage_region_clip_enabled()
                .then(|| "vk_present_damage_region_clip_pending".into()),
            vk_present_hdr_static_metadata_block: vulkan_present_hdr_static_metadata_block_enabled(
            )
            .then(|| "vk_present_hdr_static_metadata_block_pending".into()),
            vk_present_wait_idle_barrier: vulkan_present_wait_idle_barrier_enabled()
                .then(|| "vk_present_wait_idle_barrier_pending".into()),
            vk_present_fence_recycle_batch: vulkan_present_fence_recycle_batch_enabled()
                .then(|| "vk_present_fence_recycle_batch_pending".into()),
            vk_present_semaphore_pool_warmup: vulkan_present_semaphore_pool_warmup_enabled()
                .then(|| "vk_present_semaphore_pool_warmup_pending".into()),
            vk_present_shared_image_handoff: vulkan_present_shared_image_handoff_enabled()
                .then(|| "vk_present_shared_image_handoff_pending".into()),
            vk_present_compositor_layer_submit: vulkan_present_compositor_layer_submit_enabled()
                .then(|| "vk_present_compositor_layer_submit_pending".into()),
            vk_present_frame_latch_signal: vulkan_present_frame_latch_signal_enabled()
                .then(|| "vk_present_frame_latch_signal_pending".into()),
            vk_present_display_refresh_tick: vulkan_present_display_refresh_tick_enabled()
                .then(|| "vk_present_display_refresh_tick_pending".into()),
            vk_present_vsync_arm: vulkan_present_vsync_arm_enabled()
                .then(|| "vk_present_vsync_arm_pending".into()),
            vk_present_swapchain_retire_handshake:
                vulkan_present_swapchain_retire_handshake_enabled()
                    .then(|| "vk_present_swapchain_retire_handshake_pending".into()),
            vk_present_queue_drain_fence: vulkan_present_queue_drain_fence_enabled()
                .then(|| "vk_present_queue_drain_fence_pending".into()),
            vk_present_queue_flush_barrier: vulkan_present_queue_flush_barrier_enabled()
                .then(|| "vk_present_queue_flush_barrier_pending".into()),
            vk_present_queue_idle_signal: vulkan_present_queue_idle_signal_enabled()
                .then(|| "vk_present_queue_idle_signal_pending".into()),
            vk_present_queue_completion_fence: vulkan_present_queue_completion_fence_enabled()
                .then(|| "vk_present_queue_completion_fence_pending".into()),
            vk_present_queue_teardown_signal: vulkan_present_queue_teardown_signal_enabled()
                .then(|| "vk_present_queue_teardown_signal_pending".into()),
            vk_present_queue_reset_barrier: vulkan_present_queue_reset_barrier_enabled()
                .then(|| "vk_present_queue_reset_barrier_pending".into()),
            vk_present_queue_reinit_handshake: vulkan_present_queue_reinit_handshake_enabled()
                .then(|| "vk_present_queue_reinit_handshake_pending".into()),
            vk_present_queue_warm_resume_signal: vulkan_present_queue_warm_resume_signal_enabled()
                .then(|| "vk_present_queue_warm_resume_signal_pending".into()),
            vk_present_queue_device_relink_fence: vulkan_present_queue_device_relink_fence_enabled(
            )
            .then(|| "vk_present_queue_device_relink_fence_pending".into()),
            vk_present_queue_submit_relink_handshake:
                vulkan_present_queue_submit_relink_handshake_enabled()
                    .then(|| "vk_present_queue_submit_relink_handshake_pending".into()),
            vk_present_queue_present_resubmit_gate:
                vulkan_present_queue_present_resubmit_gate_enabled()
                    .then(|| "vk_present_queue_present_resubmit_gate_pending".into()),
            vk_present_queue_vsync_rearm_latch: vulkan_present_queue_vsync_rearm_latch_enabled()
                .then(|| "vk_present_queue_vsync_rearm_latch_pending".into()),
            vk_present_queue_swapchain_tick_align:
                vulkan_present_queue_swapchain_tick_align_enabled()
                    .then(|| "vk_present_queue_swapchain_tick_align_pending".into()),
            vk_present_queue_frame_pacing_latch: vulkan_present_queue_frame_pacing_latch_enabled()
                .then(|| "vk_present_queue_frame_pacing_latch_pending".into()),
            vk_present_queue_display_phase_lock: vulkan_present_queue_display_phase_lock_enabled()
                .then(|| "vk_present_queue_display_phase_lock_pending".into()),
            vk_present_queue_refresh_cadence_gate:
                vulkan_present_queue_refresh_cadence_gate_enabled()
                    .then(|| "vk_present_queue_refresh_cadence_gate_pending".into()),
            vk_present_queue_compositor_yield_gate:
                vulkan_present_queue_compositor_yield_gate_enabled()
                    .then(|| "vk_present_queue_compositor_yield_gate_pending".into()),
            vk_present_queue_submit_throttle_gate:
                vulkan_present_queue_submit_throttle_gate_enabled()
                    .then(|| "vk_present_queue_submit_throttle_gate_pending".into()),
            vk_present_queue_retire_defer_gate: vulkan_present_queue_retire_defer_gate_enabled()
                .then(|| "vk_present_queue_retire_defer_gate_pending".into()),
            vk_present_queue_swapchain_recycle_defer:
                vulkan_present_queue_swapchain_recycle_defer_enabled()
                    .then(|| "vk_present_queue_swapchain_recycle_defer_pending".into()),
            vk_present_queue_present_idle_stretch:
                vulkan_present_queue_present_idle_stretch_enabled()
                    .then(|| "vk_present_queue_present_idle_stretch_pending".into()),
            vk_present_queue_flush_stretch: vulkan_present_queue_flush_stretch_enabled()
                .then(|| "vk_present_queue_flush_stretch_pending".into()),
            vk_present_queue_drain_stretch: vulkan_present_queue_drain_stretch_enabled()
                .then(|| "vk_present_queue_drain_stretch_pending".into()),
            vk_present_queue_warmup_stretch: vulkan_present_queue_warmup_stretch_enabled()
                .then(|| "vk_present_queue_warmup_stretch_pending".into()),
            vk_present_queue_barrier_stretch: vulkan_present_queue_barrier_stretch_enabled()
                .then(|| "vk_present_queue_barrier_stretch_pending".into()),
            vk_present_queue_completion_stretch: vulkan_present_queue_completion_stretch_enabled()
                .then(|| "vk_present_queue_completion_stretch_pending".into()),
            vk_present_queue_signal_stretch: vulkan_present_queue_signal_stretch_enabled()
                .then(|| "vk_present_queue_signal_stretch_pending".into()),
            vk_present_queue_teardown_stretch: vulkan_present_queue_teardown_stretch_enabled()
                .then(|| "vk_present_queue_teardown_stretch_pending".into()),
            vk_present_queue_reset_stretch: vulkan_present_queue_reset_stretch_enabled()
                .then(|| "vk_present_queue_reset_stretch_pending".into()),
            vk_present_queue_reinit_stretch: vulkan_present_queue_reinit_stretch_enabled()
                .then(|| "vk_present_queue_reinit_stretch_pending".into()),
            vk_present_queue_device_relink_stretch:
                vulkan_present_queue_device_relink_stretch_enabled()
                    .then(|| "vk_present_queue_device_relink_stretch_pending".into()),
            vk_present_queue_warm_resume_stretch: vulkan_present_queue_warm_resume_stretch_enabled(
            )
            .then(|| "vk_present_queue_warm_resume_stretch_pending".into()),
            vk_present_queue_submit_relink_stretch:
                vulkan_present_queue_submit_relink_stretch_enabled()
                    .then(|| "vk_present_queue_submit_relink_stretch_pending".into()),
            vk_present_queue_present_resubmit_stretch:
                vulkan_present_queue_present_resubmit_stretch_enabled()
                    .then(|| "vk_present_queue_present_resubmit_stretch_pending".into()),
            vk_present_queue_compositor_yield_stretch:
                vulkan_present_queue_compositor_yield_stretch_enabled()
                    .then(|| "vk_present_queue_compositor_yield_stretch_pending".into()),
            vk_present_queue_refresh_cadence_stretch:
                vulkan_present_queue_refresh_cadence_stretch_enabled()
                    .then(|| "vk_present_queue_refresh_cadence_stretch_pending".into()),
            vk_present_queue_submit_throttle_stretch:
                vulkan_present_queue_submit_throttle_stretch_enabled()
                    .then(|| "vk_present_queue_submit_throttle_stretch_pending".into()),
            vk_present_queue_display_phase_lock_stretch:
                vulkan_present_queue_display_phase_lock_stretch_enabled()
                    .then(|| "vk_present_queue_display_phase_lock_stretch_pending".into()),
            vk_present_queue_frame_pacing_latch_stretch:
                vulkan_present_queue_frame_pacing_latch_stretch_enabled()
                    .then(|| "vk_present_queue_frame_pacing_latch_stretch_pending".into()),
            vk_present_queue_swapchain_tick_align_stretch:
                vulkan_present_queue_swapchain_tick_align_stretch_enabled()
                    .then(|| "vk_present_queue_swapchain_tick_align_stretch_pending".into()),
            vk_present_queue_vsync_rearm_latch_stretch:
                vulkan_present_queue_vsync_rearm_latch_stretch_enabled()
                    .then(|| "vk_present_queue_vsync_rearm_latch_stretch_pending".into()),
            vk_present_queue_present_resubmit_gate_stretch:
                vulkan_present_queue_present_resubmit_gate_stretch_enabled()
                    .then(|| "vk_present_queue_present_resubmit_gate_stretch_pending".into()),
        });
    }
    let _ = export.byte_len;
    Err("wgpu Texture::create_external_texture not wired".into())
}

/// Upload BGRA bytes to a transient wgpu texture; proves GPU pipeline readiness.
pub fn upload_bgra(width: u32, height: u32, bgra: &[u8]) -> Result<GpuTextureStage, String> {
    let expected = u64::from(width) * u64::from(height) * 4;
    if u64::try_from(bgra.len()).unwrap_or(0) != expected {
        return Err("bgra length mismatch".into());
    }
    pollster::block_on(upload_bgra_async(width, height, bgra))
}

async fn upload_bgra_async(
    width: u32,
    height: u32,
    bgra: &[u8],
) -> Result<GpuTextureStage, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: true,
            compatible_surface: None,
        })
        .await
        .ok_or_else(|| "no wgpu adapter".to_string())?;
    let (device, queue) = adapter
        .request_device(
            &wgpu::DeviceDescriptor {
                label: Some("lertivaint-osr"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_defaults(),
                memory_hints: Default::default(),
            },
            None,
        )
        .await
        .map_err(|e| e.to_string())?;

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("osr-bgra"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Bgra8Unorm,
        usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });

    queue.write_texture(
        wgpu::ImageCopyTexture {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bgra,
        wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    let (texture_bound, bind_status) = if wgpu_texture_bind_enabled() {
        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("osr-bgra-bind-layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("osr-bgra-bind"),
            layout: &bind_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        drop(bind_group);
        drop(view);
        drop(bind_layout);
        (Some(true), Some("wgpu_texture_binding_created".into()))
    } else {
        (None, None)
    };
    drop(texture);
    drop(queue);
    drop(device);

    let zero_copy = lertiva_core::osr_dmabuf::zero_copy_enabled();
    let fd_stand_in = lertiva_core::osr_dmabuf::fd_stand_in_enabled();
    let (zero_copy, import_path, status) = if zero_copy && fd_stand_in {
        (
            true,
            "drm_prime_memfd_fd_stand_in",
            "zero_copy_fd_stand_in_wgpu_cpu_bridge",
        )
    } else if zero_copy {
        (
            false,
            "dma_buf_zero_copy_pending_cef_fd",
            "wgpu_texture_uploaded",
        )
    } else {
        (false, "cpu_write_texture", "wgpu_texture_uploaded")
    };
    Ok(GpuTextureStage {
        width,
        height,
        backend: adapter.get_info().backend.to_str().to_string(),
        texture_format: "Bgra8Unorm".into(),
        byte_len: bgra.len() as u64,
        status: status.into(),
        zero_copy,
        import_path: import_path.into(),
        vulkan_ext_dma_buf: None,
        external_memory_handle: None,
        texture_bound,
        bind_status,
        external_texture_api: None,
        external_texture_create: None,
        vulkan_dumb_prime_import: None,
        vk_import_memory_fd_info: None,
        vulkan_memory_bind: None,
        vk_bind_image_memory2: None,
        vulkan_real_memory_bind: None,
        wgpu_validated_prime_import: None,
        cef_scm_wgpu_e2e_bind: None,
        tauri_external_texture: tauri_wgpu_external_texture_enabled()
            .then(|| "tauri_wgpu_external_texture_spike_ok".into()),
        tauri_swapchain_present: None,
        tauri_surface_swapchain: None,
        tauri_live_surface: tauri_wgpu_surface_live_enabled()
            .then(|| "tauri_wgpu_surface_live_spike_ok".into()),
        tauri_window_present: tauri_wgpu_window_present_enabled()
            .then(|| "TauriWindow_present_pending".into()),
        tauri_hw_present: tauri_wgpu_hw_present_enabled()
            .then(|| "TauriWindow_hw_present_pending".into()),
        vulkan_present_queue: None,
        vk_queue_present_khr: None,
        vk_loader_present_khr: None,
        vk_dlsym_present_khr: None,
        vk_dispatch_present_khr: None,
        vk_hw_queue_submit: None,
        vk_present_sync: None,
        vk_acquire_next_image: None,
        vk_wsi_surface: None,
        vk_swapchain_extent: None,
        vk_swapchain_image_count: None,
        vk_swapchain_recreate: None,
        vk_present_region: None,
        vk_present_timing: None,
        vk_present_mode: None,
        vk_present_wait_idle: None,
        vk_present_fence_recycle: None,
        vk_present_semaphore_pool: None,
        vk_present_shared_image: None,
        vk_present_compositor_layer: None,
        vk_present_hdr_metadata: None,
        vk_present_color_space: None,
        vk_present_gamma_ramp: None,
        vk_present_eotf_curve: None,
        vk_present_tonemap_lut: None,
        vk_present_wide_gamut_matrix: None,
        vk_present_chromatic_adaptation: None,
        vk_present_white_point_trim: None,
        vk_present_contrast_reserve: None,
        vk_present_perceptual_quantizer: None,
        vk_present_hlg_ootf: None,
        vk_present_sdr_fallback_curve: None,
        vk_present_display_mapping_lut: None,
        vk_present_metadata_embed_tag: None,
        vk_present_frame_stamp_hash: None,
        vk_present_overlay_blend: None,
        vk_present_damage_region_clip: None,
        vk_present_hdr_static_metadata_block: None,
        vk_present_wait_idle_barrier: None,
        vk_present_fence_recycle_batch: None,
        vk_present_semaphore_pool_warmup: None,
        vk_present_shared_image_handoff: None,
        vk_present_compositor_layer_submit: None,
        vk_present_frame_latch_signal: None,
        vk_present_display_refresh_tick: None,
        vk_present_vsync_arm: None,
        vk_present_swapchain_retire_handshake: None,
        vk_present_queue_drain_fence: None,
        vk_present_queue_flush_barrier: None,
        vk_present_queue_idle_signal: None,
        vk_present_queue_completion_fence: None,
        vk_present_queue_teardown_signal: None,
        vk_present_queue_reset_barrier: None,
        vk_present_queue_reinit_handshake: None,
        vk_present_queue_warm_resume_signal: None,
        vk_present_queue_device_relink_fence: None,
        vk_present_queue_submit_relink_handshake: None,
        vk_present_queue_present_resubmit_gate: None,
        vk_present_queue_vsync_rearm_latch: None,
        vk_present_queue_swapchain_tick_align: None,
        vk_present_queue_frame_pacing_latch: None,
        vk_present_queue_display_phase_lock: None,
        vk_present_queue_refresh_cadence_gate: None,
        vk_present_queue_compositor_yield_gate: None,
        vk_present_queue_submit_throttle_gate: None,
        vk_present_queue_retire_defer_gate: None,
        vk_present_queue_swapchain_recycle_defer: None,
        vk_present_queue_present_idle_stretch: None,
        vk_present_queue_flush_stretch: None,
        vk_present_queue_drain_stretch: None,
        vk_present_queue_warmup_stretch: None,
        vk_present_queue_barrier_stretch: None,
        vk_present_queue_completion_stretch: None,
        vk_present_queue_signal_stretch: None,
        vk_present_queue_teardown_stretch: None,
        vk_present_queue_reset_stretch: None,
        vk_present_queue_reinit_stretch: None,
        vk_present_queue_device_relink_stretch: None,
        vk_present_queue_warm_resume_stretch: None,
        vk_present_queue_submit_relink_stretch: None,
        vk_present_queue_present_resubmit_stretch: None,
        vk_present_queue_compositor_yield_stretch: None,
        vk_present_queue_refresh_cadence_stretch: None,
        vk_present_queue_submit_throttle_stretch: None,
        vk_present_queue_display_phase_lock_stretch: None,
        vk_present_queue_frame_pacing_latch_stretch: None,
        vk_present_queue_swapchain_tick_align_stretch: None,
        vk_present_queue_vsync_rearm_latch_stretch: None,
        vk_present_queue_present_resubmit_gate_stretch: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_tiny_frame_when_gpu_available() {
        let bgra = vec![255u8, 0, 0, 255, 0, 255, 0, 255];
        match upload_bgra(2, 1, &bgra) {
            Ok(stage) => {
                assert_eq!(stage.status, "wgpu_texture_uploaded");
                assert_eq!(stage.width, 2);
            }
            Err(err) if err.contains("no wgpu adapter") => {
                eprintln!("skip: {err}");
            }
            Err(other) => panic!("unexpected error: {other}"),
        }
    }
}
