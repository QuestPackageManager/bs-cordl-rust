use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeName")]
cordl_type! {
    #[il2cpp("System", "TypeName", feature = "System+TypeName")]
    interface TypeName, contract = TypeName_Methods {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::System::TypeName>>,
        }
        methods {
            virtual(0) fn get_DisplayName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
