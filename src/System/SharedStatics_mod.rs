use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+SharedStatics")]
cordl_type! {
    #[il2cpp("System", "SharedStatics", feature = "System+SharedStatics")]
    class SharedStatics: __il::Il2CppObject {
        fields {
            pub _maker: __il::Gc<crate::System::Security::Util::Tokenizer_StringMaker>,
        }
        methods {
            static fn GetSharedStringMaker() -> __il::Gc<crate::System::Security::Util::Tokenizer_StringMaker>;
            ctor fn New();
            static fn ReleaseSharedStringMaker(maker: __il::ByRefMut<__il::Gc<crate::System::Security::Util::Tokenizer_StringMaker>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
