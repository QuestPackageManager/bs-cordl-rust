use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+DiscriminatedUnionConverter")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "DiscriminatedUnionConverter", feature = "Newtonsoft+Json+Converters+DiscriminatedUnionConverter")]
    class DiscriminatedUnionConverter: crate::Newtonsoft::Json::JsonConverter {
        consts {
            CasePropertyName: &'static str = "Case";
            FieldsPropertyName: &'static str = "Fields";
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+Converters+DiscriminatedUnionConverter+Union")]
            pub Union = crate::Newtonsoft::Json::Converters::DiscriminatedUnionConverter_Union;
            #[cfg(feature = "Newtonsoft+Json+Converters+DiscriminatedUnionConverter+UnionCase")]
            pub UnionCase = crate::Newtonsoft::Json::Converters::DiscriminatedUnionConverter_UnionCase;
        }
        methods {
            virtual(6) fn CanConvert(objectType: __il::Gc<crate::System::Type>) -> bool;
            static fn CreateUnion(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Newtonsoft::Json::Converters::DiscriminatedUnionConverter_Union>;
            static fn CreateUnionTypeLookup(t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            ctor fn New();
            virtual(5) fn ReadJson(reader: __il::Gc<crate::Newtonsoft::Json::JsonReader>, objectType: __il::Gc<crate::System::Type>, existingValue: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(4) fn WriteJson(writer: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, value: __il::Gc<__il::Il2CppObject>, serializer: __il::Gc<crate::Newtonsoft::Json::JsonSerializer>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+DiscriminatedUnionConverter+Union")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "DiscriminatedUnionConverter/Union", feature = "Newtonsoft+Json+Converters+DiscriminatedUnionConverter+Union")]
    class DiscriminatedUnionConverter_Union: __il::Il2CppObject {
        fields {
            pub TagReader: __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpFunction>,
            pub Cases: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::DiscriminatedUnionConverter_UnionCase>>>,
        }
        methods {
            ctor fn New(tagReader: __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpFunction>, cases: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::DiscriminatedUnionConverter_UnionCase>>>);
            inst fn _ctor(tagReader: __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpFunction>, cases: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Newtonsoft::Json::Converters::DiscriminatedUnionConverter_UnionCase>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+Converters+DiscriminatedUnionConverter+UnionCase")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Converters", "DiscriminatedUnionConverter/UnionCase", feature = "Newtonsoft+Json+Converters+DiscriminatedUnionConverter+UnionCase")]
    class DiscriminatedUnionConverter_UnionCase: __il::Il2CppObject {
        fields {
            pub Tag: i32,
            pub Name: __il::Gc<__il::Il2CppString>,
            pub Fields: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::PropertyInfo>>>,
            pub FieldReader: __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpFunction>,
            pub Constructor: __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpFunction>,
        }
        methods {
            ctor fn New(tag: i32, name: __il::Gc<__il::Il2CppString>, fields: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::PropertyInfo>>>, fieldReader: __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpFunction>, constructor: __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpFunction>);
            inst fn _ctor(tag: i32, name: __il::Gc<__il::Il2CppString>, fields: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::PropertyInfo>>>, fieldReader: __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpFunction>, constructor: __il::Gc<crate::Newtonsoft::Json::Utilities::FSharpFunction>) = ".ctor";
        }
    }
}
