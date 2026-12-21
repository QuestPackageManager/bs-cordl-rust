use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+CmsAttributeTableGenerationException")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "CmsAttributeTableGenerationException", feature = "Org+BouncyCastle+Cms+CmsAttributeTableGenerationException")]
    class CmsAttributeTableGenerationException: crate::Org::BouncyCastle::Cms::CmsException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(name: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(name: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>) = ".ctor";
        }
    }
}
