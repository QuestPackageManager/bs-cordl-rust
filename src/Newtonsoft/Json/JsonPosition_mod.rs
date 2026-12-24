use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+JsonPosition")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "JsonPosition", feature = "Newtonsoft+Json+JsonPosition")]
    struct JsonPosition {
        fields {
            pub Type: crate::Newtonsoft::Json::JsonContainerType,
            pub Position: i32,
            pub PropertyName: __il::Gc<__il::Il2CppString>,
            pub HasIndex: bool,
        }
        methods {
            static fn BuildPath(positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::Newtonsoft::Json::JsonPosition>>, currentPosition: crate::System::Nullable_1<crate::Newtonsoft::Json::JsonPosition>) -> __il::Gc<__il::Il2CppString>;
            inst fn CalculateLength() -> i32;
            static fn FormatMessage(lineInfo: __il::Gc<crate::Newtonsoft::Json::IJsonLineInfo>, path: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn TypeHasIndex(_cordl_type: crate::Newtonsoft::Json::JsonContainerType) -> bool;
            inst fn WriteTo(sb: __il::Gc<crate::System::Text::StringBuilder>, writer: __il::ByRefMut<__il::Gc<crate::System::IO::StringWriter>>, buffer: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Il2CppChar>>>);
            inst fn _ctor(_cordl_type: crate::Newtonsoft::Json::JsonContainerType) = ".ctor";
        }
    }
}
