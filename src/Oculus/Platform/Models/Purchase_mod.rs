use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Purchase")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "Purchase", feature = "Oculus+Platform+Models+Purchase")]
    class Purchase: __il::Il2CppObject {
        fields {
            pub DeveloperPayload: __il::Gc<__il::Il2CppString>,
            pub ExpirationTime: crate::System::DateTime,
            pub GrantTime: crate::System::DateTime,
            pub _cordl_ID: __il::Gc<__il::Il2CppString>,
            pub ReportingId: __il::Gc<__il::Il2CppString>,
            pub Sku: __il::Gc<__il::Il2CppString>,
            pub Type: crate::Oculus::Platform::ProductType,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
