use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TimeHelper")]
cordl_type! {
    #[il2cpp("", "TimeHelper", feature = "TimeHelper")]
    class TimeHelper: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _DeltaTime_k__BackingField: f32,
            pub _FixedDeltaTime_k__BackingField: f32,
            pub _InterpolationFactor_k__BackingField: f32,
            pub _TimeHelperOffset_k__BackingField: crate::UnityEngine::Vector4,
            pub _time: f32,
            pub _baseFrameCount: i32,
            pub _accumulator: f32,
            pub _shouldResetAccumulator: bool,
        }
        methods {
            inst fn Awake();
            static fn EncodeTimeAsVector(_cordl_time: f32) -> crate::UnityEngine::Vector4;
            inst fn FixedUpdate();
            inst fn GetFrameCount() -> i32;
            static fn GetShaderTimeValue() -> f32;
            ctor fn New();
            inst fn SetCommandBufferTimeProperties(commandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn SetTime(_cordl_time: f32);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_DeltaTime() -> f32;
            inst fn get_FixedDeltaTime() -> f32;
            inst fn get_InterpolationFactor() -> f32;
            inst fn get_Time() -> f32;
            inst fn get_TimeHelperOffset() -> crate::UnityEngine::Vector4;
            inst fn set_DeltaTime(value: f32);
            inst fn set_FixedDeltaTime(value: f32);
            inst fn set_InterpolationFactor(value: f32);
            inst fn set_Time(value: f32);
            inst fn set_TimeHelperOffset(value: crate::UnityEngine::Vector4);
        }
    }
}
