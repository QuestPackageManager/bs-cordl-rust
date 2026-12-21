use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Nullable")]
cordl_type! {
    #[il2cpp("System", "Nullable", feature = "System+Nullable")]
    class Nullable: __il::Il2CppObject {
        methods {
            static fn GetUnderlyingType(nullableType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
        }
    }
}
