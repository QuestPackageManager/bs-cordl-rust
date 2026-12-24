use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ReflectionProbe")]
cordl_type! {
    #[il2cpp("UnityEngine", "ReflectionProbe", feature = "UnityEngine+ReflectionProbe")]
    class ReflectionProbe: crate::UnityEngine::Behaviour, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+ReflectionProbe+ReflectionProbeEvent")]
            pub ReflectionProbeEvent = crate::UnityEngine::ReflectionProbe_ReflectionProbeEvent;
        }
        methods {
            static fn BlendCubemap(src: __il::Gc<crate::UnityEngine::Texture>, dst: __il::Gc<crate::UnityEngine::Texture>, blend: f32, target: __il::Gc<crate::UnityEngine::RenderTexture>) -> bool;
            static fn BlendCubemap_Injected(src: crate::System::IntPtr, dst: crate::System::IntPtr, blend: f32, target: crate::System::IntPtr) -> bool;
            static fn CallReflectionProbeEvent(probe: __il::Gc<crate::UnityEngine::ReflectionProbe>, probeEvent: crate::UnityEngine::ReflectionProbe_ReflectionProbeEvent);
            static fn CallSetDefaultReflection(defaultReflectionCubemap: __il::Gc<crate::UnityEngine::Texture>);
            inst fn IsFinishedRendering(renderId: i32) -> bool;
            static fn IsFinishedRendering_Injected(_unity_self: crate::System::IntPtr, renderId: i32) -> bool;
            ctor fn New();
            inst fn RenderProbe_0() -> i32 = "RenderProbe";
            inst fn RenderProbe_RenderTexture1(targetTexture: __il::Gc<crate::UnityEngine::RenderTexture>) -> i32 = "RenderProbe";
            inst fn Reset();
            static fn Reset_Injected(_unity_self: crate::System::IntPtr);
            inst fn ScheduleRender(timeSlicingMode: crate::UnityEngine::Rendering::ReflectionProbeTimeSlicingMode, targetTexture: __il::Gc<crate::UnityEngine::RenderTexture>) -> i32;
            static fn ScheduleRender_Injected(_unity_self: crate::System::IntPtr, timeSlicingMode: crate::UnityEngine::Rendering::ReflectionProbeTimeSlicingMode, targetTexture: crate::System::IntPtr) -> i32;
            static fn UpdateCachedState();
            inst fn _ctor() = ".ctor";
            static fn add_defaultReflectionSet(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Cubemap>>>);
            static fn add_defaultReflectionTexture(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Texture>>>);
            static fn add_reflectionProbeChanged(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::ReflectionProbe>, crate::UnityEngine::ReflectionProbe_ReflectionProbeEvent>>);
            inst fn get_backgroundColor() -> crate::UnityEngine::Color;
            static fn get_backgroundColor_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn get_bakedTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            static fn get_bakedTexture_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_blendDistance() -> f32;
            static fn get_blendDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_bounds() -> crate::UnityEngine::Bounds;
            static fn get_bounds_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bounds>);
            inst fn get_boxProjection() -> bool;
            static fn get_boxProjection_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_center() -> crate::UnityEngine::Vector3;
            static fn get_center_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_clearFlags() -> crate::UnityEngine::Rendering::ReflectionProbeClearFlags;
            static fn get_clearFlags_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Rendering::ReflectionProbeClearFlags;
            inst fn get_cullingMask() -> i32;
            static fn get_cullingMask_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_customBakedTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            static fn get_customBakedTexture_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn get_defaultTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            static fn get_defaultTextureHDRDecodeValues() -> crate::UnityEngine::Vector4;
            static fn get_defaultTextureHDRDecodeValues_Injected(ret: __il::ByRefMut<crate::UnityEngine::Vector4>);
            static fn get_defaultTexture_Injected() -> crate::System::IntPtr;
            inst fn get_farClipPlane() -> f32;
            static fn get_farClipPlane_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_hdr() -> bool;
            static fn get_hdr_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_importance() -> i32;
            static fn get_importance_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_intensity() -> f32;
            static fn get_intensity_Injected(_unity_self: crate::System::IntPtr) -> f32;
            static fn get_maxBakedCubemapResolution() -> i32;
            static fn get_minBakedCubemapResolution() -> i32;
            inst fn get_mode() -> crate::UnityEngine::Rendering::ReflectionProbeMode;
            static fn get_mode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Rendering::ReflectionProbeMode;
            inst fn get_nearClipPlane() -> f32;
            static fn get_nearClipPlane_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_realtimeTexture() -> __il::Gc<crate::UnityEngine::RenderTexture>;
            static fn get_realtimeTexture_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_refreshMode() -> crate::UnityEngine::Rendering::ReflectionProbeRefreshMode;
            static fn get_refreshMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Rendering::ReflectionProbeRefreshMode;
            inst fn get_renderDynamicObjects() -> bool;
            static fn get_renderDynamicObjects_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_resolution() -> i32;
            static fn get_resolution_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_shadowDistance() -> f32;
            static fn get_shadowDistance_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_size() -> crate::UnityEngine::Vector3;
            static fn get_size_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_texture() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn get_textureHDRDecodeValues() -> crate::UnityEngine::Vector4;
            static fn get_textureHDRDecodeValues_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector4>);
            static fn get_texture_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_timeSlicingMode() -> crate::UnityEngine::Rendering::ReflectionProbeTimeSlicingMode;
            static fn get_timeSlicingMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Rendering::ReflectionProbeTimeSlicingMode;
            inst fn get_type() -> crate::UnityEngine::Rendering::ReflectionProbeType;
            static fn get_type_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Rendering::ReflectionProbeType;
            static fn remove_defaultReflectionSet(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Cubemap>>>);
            static fn remove_defaultReflectionTexture(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::Texture>>>);
            static fn remove_reflectionProbeChanged(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::ReflectionProbe>, crate::UnityEngine::ReflectionProbe_ReflectionProbeEvent>>);
            inst fn set_backgroundColor(value: crate::UnityEngine::Color);
            static fn set_backgroundColor_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Color>);
            inst fn set_bakedTexture(value: __il::Gc<crate::UnityEngine::Texture>);
            static fn set_bakedTexture_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_blendDistance(value: f32);
            static fn set_blendDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_boxProjection(value: bool);
            static fn set_boxProjection_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_center(value: crate::UnityEngine::Vector3);
            static fn set_center_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_clearFlags(value: crate::UnityEngine::Rendering::ReflectionProbeClearFlags);
            static fn set_clearFlags_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Rendering::ReflectionProbeClearFlags);
            inst fn set_cullingMask(value: i32);
            static fn set_cullingMask_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_customBakedTexture(value: __il::Gc<crate::UnityEngine::Texture>);
            static fn set_customBakedTexture_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_farClipPlane(value: f32);
            static fn set_farClipPlane_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_hdr(value: bool);
            static fn set_hdr_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_importance(value: i32);
            static fn set_importance_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_intensity(value: f32);
            static fn set_intensity_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_mode(value: crate::UnityEngine::Rendering::ReflectionProbeMode);
            static fn set_mode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Rendering::ReflectionProbeMode);
            inst fn set_nearClipPlane(value: f32);
            static fn set_nearClipPlane_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_realtimeTexture(value: __il::Gc<crate::UnityEngine::RenderTexture>);
            static fn set_realtimeTexture_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_refreshMode(value: crate::UnityEngine::Rendering::ReflectionProbeRefreshMode);
            static fn set_refreshMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Rendering::ReflectionProbeRefreshMode);
            inst fn set_renderDynamicObjects(value: bool);
            static fn set_renderDynamicObjects_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_resolution(value: i32);
            static fn set_resolution_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_shadowDistance(value: f32);
            static fn set_shadowDistance_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_size(value: crate::UnityEngine::Vector3);
            static fn set_size_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_timeSlicingMode(value: crate::UnityEngine::Rendering::ReflectionProbeTimeSlicingMode);
            static fn set_timeSlicingMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Rendering::ReflectionProbeTimeSlicingMode);
            inst fn set_type(value: crate::UnityEngine::Rendering::ReflectionProbeType);
            static fn set_type_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::Rendering::ReflectionProbeType);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ReflectionProbe+ReflectionProbeEvent")]
cordl_type! {
    #[il2cpp("UnityEngine", "ReflectionProbe/ReflectionProbeEvent")]
    enum ReflectionProbe_ReflectionProbeEvent: i32 {
        ReflectionProbeAdded = 0i32,
        ReflectionProbeRemoved = 1i32,
    }
}
