use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidSensorState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidSensorState", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidSensorState")]
    struct AndroidSensorState {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub data: crate::UnityEngine::InputSystem::Android::LowLevel::AndroidSensorState__data_e__FixedBuffer,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidSensorState+_data_e__FixedBuffer")]
            pub _data_e__FixedBuffer = crate::UnityEngine::InputSystem::Android::LowLevel::AndroidSensorState__data_e__FixedBuffer;
        }
        methods {
            inst fn WithData(data: __il::Gc<__il::Il2CppArray<f32>>) -> crate::UnityEngine::InputSystem::Android::LowLevel::AndroidSensorState;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+Android+LowLevel+AndroidSensorState+_data_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Android.LowLevel", "AndroidSensorState/<data>e__FixedBuffer", feature = "UnityEngine+InputSystem+Android+LowLevel+AndroidSensorState+_data_e__FixedBuffer")]
    struct AndroidSensorState__data_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<60, u8>,
        }
    }
}
