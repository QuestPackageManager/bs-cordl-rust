use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LinkedAccount")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LinkedAccount", feature = "Oculus+Platform+Models+LinkedAccount")]
    class LinkedAccount: __il::Il2CppObject {
        fields {
            pub AccessToken: __il::Gc<__il::Il2CppString>,
            pub ServiceProvider: crate::Oculus::Platform::ServiceProvider,
            pub UserId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
