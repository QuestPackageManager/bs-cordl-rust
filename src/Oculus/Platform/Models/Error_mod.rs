use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Error")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "Error", feature = "Oculus+Platform+Models+Error")]
    class Error: __il::Il2CppObject {
        fields {
            pub Code: i32,
            pub HttpCode: i32,
            pub Message: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(code: i32, message: __il::Gc<__il::Il2CppString>, httpCode: i32);
            inst fn _ctor(code: i32, message: __il::Gc<__il::Il2CppString>, httpCode: i32) = ".ctor";
        }
    }
}
