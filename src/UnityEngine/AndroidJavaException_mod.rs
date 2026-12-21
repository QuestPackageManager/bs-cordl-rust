use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AndroidJavaException")]
cordl_type! {
    #[il2cpp("UnityEngine", "AndroidJavaException", feature = "UnityEngine+AndroidJavaException")]
    class AndroidJavaException: crate::System::Exception {
        fields {
            pub mJavaStackTrace: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>, javaStackTrace: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>, javaStackTrace: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(8) fn get_StackTrace() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
