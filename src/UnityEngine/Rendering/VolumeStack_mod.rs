use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeStack")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeStack", feature = "UnityEngine+Rendering+VolumeStack")]
    class VolumeStack: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub components: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>>>,
            pub parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>,
            pub requiresReset: bool,
            pub requiresResetForAllProperties: bool,
            pub _isValid_k__BackingField: bool,
        }
        methods {
            inst fn Clear();
            inst fn Dispose();
            inst fn GetComponent_0<T>() -> T = "GetComponent";
            inst fn GetComponent_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeComponent> = "GetComponent";
            ctor fn New();
            inst fn Reload(componentTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            inst fn _ctor() = ".ctor";
            inst fn get_isValid() -> bool;
            inst fn set_isValid(value: bool);
        }
    }
}
