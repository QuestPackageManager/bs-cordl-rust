use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeIdentifier")]
cordl_type! {
    #[il2cpp("System", "TypeIdentifier", feature = "System+TypeIdentifier")]
    interface TypeIdentifier, contract = TypeIdentifier_Methods {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::System::TypeName>>,
            crate::System::TypeName,
        }
        methods {
            virtual(0) fn get_InternalName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
