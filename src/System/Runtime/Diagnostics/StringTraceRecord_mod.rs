use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+StringTraceRecord")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "StringTraceRecord", feature = "System+Runtime+Diagnostics+StringTraceRecord")]
    class StringTraceRecord: crate::System::Runtime::Diagnostics::TraceRecord {
        fields {
            pub elementName: __il::Gc<__il::Il2CppString>,
            pub content: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(elementName: __il::Gc<__il::Il2CppString>, content: __il::Gc<__il::Il2CppString>);
            virtual(4) fn WriteTo(writer: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(elementName: __il::Gc<__il::Il2CppString>, content: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
