use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+TraceRecord")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "TraceRecord", feature = "System+Runtime+Diagnostics+TraceRecord")]
    class TraceRecord: __il::Il2CppObject {
        methods {
            ctor fn New();
            virtual(4) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor() = ".ctor";
        }
    }
}
