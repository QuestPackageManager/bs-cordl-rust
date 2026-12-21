use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Xsl+Runtime+StringConcat")]
cordl_type! {
    #[il2cpp("System.Xml.Xsl.Runtime", "StringConcat", feature = "System+Xml+Xsl+Runtime+StringConcat")]
    struct StringConcat {
        fields {
            pub s1: __il::Gc<__il::Il2CppString>,
            pub s2: __il::Gc<__il::Il2CppString>,
            pub s3: __il::Gc<__il::Il2CppString>,
            pub s4: __il::Gc<__il::Il2CppString>,
            pub delimiter: __il::Gc<__il::Il2CppString>,
            pub strList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub idxStr: i32,
        }
        methods {
            inst fn Clear();
            inst fn ConcatNoDelimiter(s: __il::Gc<__il::Il2CppString>);
            inst fn GetResult() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Count() -> i32;
        }
    }
}
