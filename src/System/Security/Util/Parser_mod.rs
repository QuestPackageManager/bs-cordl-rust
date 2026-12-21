use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Util+Parser")]
cordl_type! {
    #[il2cpp("System.Security.Util", "Parser", feature = "System+Security+Util+Parser")]
    class Parser: __il::Il2CppObject {
        fields {
            pub _doc: __il::Gc<crate::System::Security::SecurityDocument>,
            pub _t: __il::Gc<crate::System::Security::Util::Tokenizer>,
        }
        methods {
            inst fn DetermineFormat(stream: __il::Gc<crate::System::Security::Util::TokenizerStream>) -> i32;
            inst fn GetRequiredSizes(stream: __il::Gc<crate::System::Security::Util::TokenizerStream>, index: __il::ByRefMut<i32>);
            inst fn GetTopElement() -> __il::Gc<crate::System::Security::SecurityElement>;
            ctor fn New_Il2CppString1(input: __il::Gc<__il::Il2CppString>);
            ctor fn New_Tokenizer0(t: __il::Gc<crate::System::Security::Util::Tokenizer>);
            inst fn ParseContents();
            inst fn _ctor_Il2CppString1(input: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Tokenizer0(t: __il::Gc<crate::System::Security::Util::Tokenizer>) = ".ctor";
        }
    }
}
