use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshGenerationCallback")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshGenerationCallback", feature = "UnityEngine+UIElements+UIR+MeshGenerationCallback")]
    class MeshGenerationCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(meshGenerationContext: __il::Gc<__il::Il2CppObject>, userData: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
