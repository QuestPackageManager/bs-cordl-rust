use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DateTimeToken")]
cordl_type! {
    #[il2cpp("System", "DateTimeToken", feature = "System+DateTimeToken")]
    struct DateTimeToken {
        fields {
            pub dtt: crate::System::DateTimeParse_DTT,
            pub suffix: crate::System::TokenType,
            pub num: i32,
        }
    }
}
