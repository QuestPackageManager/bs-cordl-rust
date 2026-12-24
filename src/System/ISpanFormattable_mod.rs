use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ISpanFormattable")]
cordl_type! {
    #[il2cpp("System", "ISpanFormattable", feature = "System+ISpanFormattable")]
    interface ISpanFormattable, contract = ISpanFormattable_Methods {
        methods {
            virtual(0) fn TryFormat(destination: crate::System::Span_1<__il::Il2CppChar>, charsWritten: __il::ByRefMut<i32>, format: crate::System::ReadOnlySpan_1<__il::Il2CppChar>, provider: __il::Gc<crate::System::IFormatProvider>) -> bool;
        }
    }
}
