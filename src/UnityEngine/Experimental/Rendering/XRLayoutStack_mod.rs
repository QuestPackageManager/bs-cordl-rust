use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRLayoutStack")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XRLayoutStack", feature = "UnityEngine+Experimental+Rendering+XRLayoutStack")]
    class XRLayoutStack: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Stack: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::UnityEngine::Experimental::Rendering::XRLayout>>>,
        }
        methods {
            inst fn Dispose();
            ctor fn New();
            inst fn Release();
            inst fn _New() -> __il::Gc<crate::UnityEngine::Experimental::Rendering::XRLayout> = "New";
            inst fn _ctor() = ".ctor";
            inst fn get_top() -> __il::Gc<crate::UnityEngine::Experimental::Rendering::XRLayout>;
        }
    }
}
