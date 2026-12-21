use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Destination")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "Destination", feature = "Oculus+Platform+Models+Destination")]
    class Destination: __il::Il2CppObject {
        fields {
            pub ApiName: __il::Gc<__il::Il2CppString>,
            pub DeeplinkMessage: __il::Gc<__il::Il2CppString>,
            pub DisplayName: __il::Gc<__il::Il2CppString>,
            pub ShareableUri: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
