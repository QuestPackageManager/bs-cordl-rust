use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+UserCapability")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "UserCapability", feature = "Oculus+Platform+Models+UserCapability")]
    class UserCapability: __il::Il2CppObject {
        fields {
            pub Description: __il::Gc<__il::Il2CppString>,
            pub IsEnabled: bool,
            pub Name: __il::Gc<__il::Il2CppString>,
            pub ReasonCode: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
