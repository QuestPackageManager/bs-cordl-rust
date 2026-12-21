use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ObjectParameter_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ObjectParameter`1", feature = "UnityEngine+Rendering+ObjectParameter_1")]
    class ObjectParameter_1<T>: crate::UnityEngine::Rendering::VolumeParameter_1<T> {
        fields {
            pub _parameters_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>,
        }
        methods {
            virtual(7) fn Interp(from: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, to: __il::Gc<crate::UnityEngine::Rendering::VolumeParameter>, t: f32);
            ctor fn New(value: T);
            inst fn _ctor(value: T) = ".ctor";
            inst fn _set_value_b__9_2(t: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::UnityEngine::Rendering::VolumeParameter> = "<set_value>b__9_2";
            inst fn get_overrideState() -> bool;
            inst fn get_parameters() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>;
            inst fn get_value() -> T;
            inst fn set_overrideState(value: bool);
            inst fn set_parameters(value: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>);
            inst fn set_value(value: T);
        }
    }
}
