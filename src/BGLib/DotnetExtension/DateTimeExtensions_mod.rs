use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+DotnetExtension+DateTimeExtensions")]
cordl_type! {
    #[il2cpp("BGLib.DotnetExtension", "DateTimeExtensions", feature = "BGLib+DotnetExtension+DateTimeExtensions")]
    class DateTimeExtensions: __il::Il2CppObject {
        consts {
            kDateFormat: &'static str = "yyyy-MM-dd";
        }
        methods {
            static fn IsAfter(dateTime: crate::System::DateTime, other: crate::System::DateTime) -> bool;
            static fn IsAfterOrDefault(dateTime: crate::System::DateTime, other: __il::Gc<__il::Il2CppString>, defaultValue: bool) -> bool;
            static fn TryParse(value: __il::Gc<__il::Il2CppString>, date: __il::ByRefMut<crate::System::DateTime>) -> bool;
        }
    }
}
