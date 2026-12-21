use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+Datatype_monthDay")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "Datatype_monthDay", feature = "System+Xml+Schema+Datatype_monthDay")]
    class Datatype_monthDay: crate::System::Xml::Schema::Datatype_dateTimeBase {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_TypeCode() -> crate::System::Xml::Schema::XmlTypeCode;
        }
    }
}
