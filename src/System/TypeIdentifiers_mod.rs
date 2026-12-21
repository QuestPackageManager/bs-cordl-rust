use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeIdentifiers")]
cordl_type! {
    #[il2cpp("System", "TypeIdentifiers", feature = "System+TypeIdentifiers")]
    class TypeIdentifiers: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+TypeIdentifiers+Display")]
            pub Display = crate::System::TypeIdentifiers_Display;
        }
        methods {
            static fn FromDisplay(displayName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::TypeIdentifier>;
        }
    }
}
#[cfg(feature = "cordl_class_System+TypeIdentifiers+Display")]
cordl_type! {
    #[il2cpp("System", "TypeIdentifiers/Display", feature = "System+TypeIdentifiers+Display")]
    class TypeIdentifiers_Display: crate::System::TypeNames_ATypeName {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::System::TypeName>>,
            crate::System::TypeIdentifier,
            crate::System::TypeName,
        }
        fields {
            pub displayName: __il::Gc<__il::Il2CppString>,
            pub internal_name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetInternalName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(displayName: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(displayName: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(6) fn get_DisplayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_InternalName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
