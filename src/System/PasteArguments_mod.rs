use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+PasteArguments")]
cordl_type! {
    #[il2cpp("System", "PasteArguments", feature = "System+PasteArguments")]
    class PasteArguments: __il::Il2CppObject {
        methods {
            static fn AppendArgument(stringBuilder: __il::Gc<crate::System::Text::StringBuilder>, argument: __il::Gc<__il::Il2CppString>);
            static fn ContainsNoWhitespaceOrQuotes(s: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
