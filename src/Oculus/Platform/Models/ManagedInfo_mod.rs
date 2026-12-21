use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+ManagedInfo")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "ManagedInfo", feature = "Oculus+Platform+Models+ManagedInfo")]
    class ManagedInfo: __il::Il2CppObject {
        fields {
            pub Department: __il::Gc<__il::Il2CppString>,
            pub Email: __il::Gc<__il::Il2CppString>,
            pub EmployeeNumber: __il::Gc<__il::Il2CppString>,
            pub ExternalId: __il::Gc<__il::Il2CppString>,
            pub Location: __il::Gc<__il::Il2CppString>,
            pub Manager: __il::Gc<__il::Il2CppString>,
            pub Name: __il::Gc<__il::Il2CppString>,
            pub OrganizationId: __il::Gc<__il::Il2CppString>,
            pub OrganizationName: __il::Gc<__il::Il2CppString>,
            pub Position: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
