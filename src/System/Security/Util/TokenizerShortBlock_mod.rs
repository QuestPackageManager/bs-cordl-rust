use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Util+TokenizerShortBlock")]
cordl_type! {
    #[il2cpp("System.Security.Util", "TokenizerShortBlock", feature = "System+Security+Util+TokenizerShortBlock")]
    class TokenizerShortBlock: __il::Il2CppObject {
        fields {
            pub m_block: __il::Gc<__il::Il2CppArray<i16>>,
            pub m_next: __il::Gc<crate::System::Security::Util::TokenizerShortBlock>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
