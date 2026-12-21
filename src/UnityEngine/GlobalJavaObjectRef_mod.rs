use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GlobalJavaObjectRef")]
cordl_type! {
    #[il2cpp("UnityEngine", "GlobalJavaObjectRef", feature = "UnityEngine+GlobalJavaObjectRef")]
    class GlobalJavaObjectRef: __il::Il2CppObject {
        fields {
            pub m_disposed: bool,
            pub m_jobject: crate::System::IntPtr,
        }
        methods {
            inst fn Dispose();
            virtual(1) fn Finalize();
            ctor fn New(jobject: crate::System::IntPtr);
            inst fn _ctor(jobject: crate::System::IntPtr) = ".ctor";
            static fn op_Implicit(obj: __il::Gc<crate::UnityEngine::GlobalJavaObjectRef>) -> crate::System::IntPtr;
        }
    }
}
