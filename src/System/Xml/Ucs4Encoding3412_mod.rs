use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Ucs4Encoding3412")]
cordl_type! {
    #[il2cpp("System.Xml", "Ucs4Encoding3412", feature = "System+Xml+Ucs4Encoding3412")]
    class Ucs4Encoding3412: crate::System::Xml::Ucs4Encoding {
        methods {
            virtual(6) fn GetPreamble() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_EncodingName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
