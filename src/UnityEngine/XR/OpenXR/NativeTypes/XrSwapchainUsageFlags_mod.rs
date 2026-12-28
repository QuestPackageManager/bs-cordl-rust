use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSwapchainUsageFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSwapchainUsageFlags")]
    enum XrSwapchainUsageFlags: u64 {
        XR_SWAPCHAIN_USAGE_COLOR_ATTACHMENT_BIT = 1u64,
        XR_SWAPCHAIN_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT = 2u64,
        XR_SWAPCHAIN_USAGE_UNORDERED_ACCESS_BIT = 4u64,
        XR_SWAPCHAIN_USAGE_TRANSFER_SRC_BIT = 8u64,
        XR_SWAPCHAIN_USAGE_TRANSFER_DST_BIT = 16u64,
        XR_SWAPCHAIN_USAGE_SAMPLED_BIT = 32u64,
        XR_SWAPCHAIN_USAGE_MUTABLE_FORMAT_BIT = 64u64,
        XR_SWAPCHAIN_USAGE_INPUT_ATTACHMENT_BIT_KHR = 128u64,
        ;
        XR_SWAPCHAIN_USAGE_INPUT_ATTACHMENT_BIT_MND = XR_SWAPCHAIN_USAGE_INPUT_ATTACHMENT_BIT_KHR,
    }
}
