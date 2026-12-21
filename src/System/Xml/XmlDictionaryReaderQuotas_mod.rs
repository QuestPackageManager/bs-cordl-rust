use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlDictionaryReaderQuotas")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlDictionaryReaderQuotas", feature = "System+Xml+XmlDictionaryReaderQuotas")]
    class XmlDictionaryReaderQuotas: __il::Il2CppObject {
        fields {
            pub readOnly: bool,
            pub maxStringContentLength: i32,
            pub maxArrayLength: i32,
            pub maxDepth: i32,
            pub maxNameTableCharCount: i32,
            pub maxBytesPerRead: i32,
            pub modifiedQuotas: crate::System::Xml::XmlDictionaryReaderQuotaTypes,
        }
        methods {
            inst fn CopyTo(quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>);
            inst fn InternalCopyTo(quotas: __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>);
            inst fn MakeReadOnly();
            ctor fn New_0();
            ctor fn New_i32_i32_i32_i32_i32_XmlDictionaryReaderQuotaTypes1(maxDepth: i32, maxStringContentLength: i32, maxArrayLength: i32, maxBytesPerRead: i32, maxNameTableCharCount: i32, modifiedQuotas: crate::System::Xml::XmlDictionaryReaderQuotaTypes);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_i32_XmlDictionaryReaderQuotaTypes1(maxDepth: i32, maxStringContentLength: i32, maxArrayLength: i32, maxBytesPerRead: i32, maxNameTableCharCount: i32, modifiedQuotas: crate::System::Xml::XmlDictionaryReaderQuotaTypes) = ".ctor";
            static fn get_Max() -> __il::Gc<crate::System::Xml::XmlDictionaryReaderQuotas>;
            inst fn get_MaxArrayLength() -> i32;
            inst fn get_MaxBytesPerRead() -> i32;
            inst fn get_MaxDepth() -> i32;
            inst fn get_MaxNameTableCharCount() -> i32;
            inst fn get_MaxStringContentLength() -> i32;
        }
    }
}
