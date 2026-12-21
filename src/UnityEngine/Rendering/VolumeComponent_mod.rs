use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeComponent")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeComponent", feature = "UnityEngine+Rendering+VolumeComponent")]
    class VolumeComponent: crate::UnityEngine::ScriptableObject {
        fields {
            pub active: bool,
            pub _displayName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub parameterList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>,
            pub m_ParameterReadOnlyCollection: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+VolumeComponent+Indent")]
            pub Indent = crate::UnityEngine::Rendering::VolumeComponent_Indent;
        }
        methods {
            inst fn AnyPropertiesIsOverridden() -> bool;
            static fn FindParameters(o: __il::Gc<__il::Il2CppObject>, parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>, filter: __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Reflection::FieldInfo>, bool>>);
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            virtual(7) fn OnDestroy();
            virtual(5) fn OnDisable();
            virtual(4) fn OnEnable();
            virtual(6) fn Override(state: __il::Gc<crate::UnityEngine::Rendering::VolumeComponent>, interpFactor: f32);
            inst fn Release();
            inst fn SetAllOverridesTo(state: bool);
            inst fn SetOverridesTo(enumerable: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>, state: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_parameters() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::UnityEngine::Rendering::VolumeParameter>>>;
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VolumeComponent+Indent")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VolumeComponent/Indent", feature = "UnityEngine+Rendering+VolumeComponent+Indent")]
    class VolumeComponent_Indent: crate::UnityEngine::PropertyAttribute {
        fields {
            pub relativeAmount: i32,
        }
        methods {
            ctor fn New(relativeAmount: i32);
            inst fn _ctor(relativeAmount: i32) = ".ctor";
        }
    }
}
