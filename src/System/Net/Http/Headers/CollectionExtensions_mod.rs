use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+CollectionExtensions")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "CollectionExtensions", feature = "System+Net+Http+Headers+CollectionExtensions")]
    class CollectionExtensions: __il::Il2CppObject {
        methods {
            static fn SequenceEqual<TSource>(first: __il::Gc<crate::System::Collections::Generic::List_1<TSource>>, second: __il::Gc<crate::System::Collections::Generic::List_1<TSource>>) -> bool;
            static fn SetValue(parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Net::Http::Headers::NameValueHeaderValue>>>, key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            static fn ToString<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>) -> __il::Gc<__il::Il2CppString>;
            static fn ToStringBuilder<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, sb: __il::Gc<crate::System::Text::StringBuilder>);
        }
    }
}
