use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXPropertyBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXPropertyBinder", feature = "UnityEngine+VFX+Utility+VFXPropertyBinder")]
    class VFXPropertyBinder: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_ExecuteInEditor: bool,
            pub m_Bindings: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::VFX::Utility::VFXBinderBase>>>,
            pub m_VisualEffect: __il::Gc<crate::UnityEngine::VFX::VisualEffect>,
        }
        methods {
            inst fn AddParameterBinder<T>() -> T;
            inst fn AddPropertyBinder<T>() -> T;
            inst fn ClearParameterBinders();
            inst fn ClearPropertyBinders();
            inst fn GetParameterBinders<T>() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn GetPropertyBinders<T>() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn Reload();
            inst fn RemoveParameterBinder(binder: __il::Gc<crate::UnityEngine::VFX::Utility::VFXBinderBase>);
            inst fn RemoveParameterBinders<T>();
            inst fn RemovePropertyBinder(binder: __il::Gc<crate::UnityEngine::VFX::Utility::VFXBinderBase>);
            inst fn RemovePropertyBinders<T>();
            inst fn Reset();
            static fn SafeDestroy(toDelete: __il::Gc<crate::UnityEngine::Object>);
            inst fn _ctor() = ".ctor";
        }
    }
}
