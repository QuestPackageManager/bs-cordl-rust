use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+CsvWriter")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "CsvWriter", feature = "BGLib+Polyglot+CsvWriter")]
    class CsvWriter: __il::Il2CppObject {
        methods {
            static fn AppendCSVLine_IEnumerable_1_0(buffer: __il::Gc<crate::System::Text::StringBuilder>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) = "AppendCSVLine";
            static fn AppendCSVLine_Il2CppArray1(buffer: __il::Gc<crate::System::Text::StringBuilder>, values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = "AppendCSVLine";
            static fn AppendElement(buffer: __il::Gc<crate::System::Text::StringBuilder>, element: __il::Gc<__il::Il2CppString>);
            static fn AppendRow(filePath: __il::Gc<__il::Il2CppString>, row: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            static fn AppendRowInternal(buffer: __il::Gc<crate::System::Text::StringBuilder>, row: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
            static fn HasEscapeChars(element: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
