use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ITupleInternal")]
cordl_type! {
    #[il2cpp("System", "ITupleInternal", feature = "System+ITupleInternal")]
    interface ITupleInternal, contract = ITupleInternal_Methods {
        implements {
            crate::System::Runtime::CompilerServices::ITuple,
        }
        methods {
            virtual(0) fn ToString(sb: __il::Gc<crate::System::Text::StringBuilder>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
