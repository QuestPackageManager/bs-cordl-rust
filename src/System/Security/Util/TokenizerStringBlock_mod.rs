use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Util+TokenizerStringBlock")]
cordl_type! {
    #[il2cpp("System.Security.Util", "TokenizerStringBlock", feature = "System+Security+Util+TokenizerStringBlock")]
    class TokenizerStringBlock: __il::Il2CppObject {
        fields {
            pub m_block: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_next: __il::Gc<crate::System::Security::Util::TokenizerStringBlock>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
