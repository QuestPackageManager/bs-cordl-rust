use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Diagnostics+DictionaryTraceRecord")]
cordl_type! {
    #[il2cpp("System.Runtime.Diagnostics", "DictionaryTraceRecord", feature = "System+Runtime+Diagnostics+DictionaryTraceRecord")]
    class DictionaryTraceRecord: crate::System::Runtime::Diagnostics::TraceRecord {
        fields {
            pub dictionary: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            ctor fn New(dictionary: __il::Gc<crate::System::Collections::IDictionary>);
            virtual(4) fn WriteTo(xml: __il::Gc<crate::System::Xml::XmlWriter>);
            inst fn _ctor(dictionary: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
        }
    }
}
