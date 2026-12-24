use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HttpHeaders")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HttpHeaders", feature = "System+Net+Http+Headers+HttpHeaders")]
    class HttpHeaders: __il::Il2CppObject, contract = HttpHeaders_Methods {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub headers: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Net::Http::Headers::HttpHeaders_HeaderBucket>>>,
            pub HeaderKind: crate::System::Net::Http::Headers::HttpHeaderKind,
            pub connectionclose: crate::System::Nullable_1<bool>,
            pub transferEncodingChunked: crate::System::Nullable_1<bool>,
        }
        types {
            #[cfg(feature = "System+Net+Http+Headers+HttpHeaders+HeaderBucket")]
            pub HeaderBucket = crate::System::Net::Http::Headers::HttpHeaders_HeaderBucket;
        }
        methods {
            inst fn AddInternal(name: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>, headerInfo: __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>, ignoreInvalid: bool) -> bool;
            inst fn AddOrRemove_Nullable_1_1<T>(name: __il::Gc<__il::Il2CppString>, value: crate::System::Nullable_1<T>) = "AddOrRemove";
            inst fn AddOrRemove_Nullable_1_Func_2_2<T>(name: __il::Gc<__il::Il2CppString>, value: crate::System::Nullable_1<T>, converter: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>) = "AddOrRemove";
            inst fn AddOrRemove_T_Func_2_0<T>(name: __il::Gc<__il::Il2CppString>, value: T, converter: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>) = "AddOrRemove";
            inst fn Add_IEnumerable_1_1(name: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) = "Add";
            inst fn Add_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) = "Add";
            inst fn CheckName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>;
            inst fn GetAllHeaderValues(bucket: __il::Gc<crate::System::Net::Http::Headers::HttpHeaders_HeaderBucket>, headerInfo: __il::Gc<crate::System::Net::Http::Headers::HeaderInfo>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::System::Collections::Generic::KeyValuePair_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>>>>;
            static fn GetKnownHeaderKind(name: __il::Gc<__il::Il2CppString>) -> crate::System::Net::Http::Headers::HttpHeaderKind;
            static fn GetSingleHeaderString(key: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetValue<T>(name: __il::Gc<__il::Il2CppString>) -> T;
            inst fn GetValues<T>(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::Http::Headers::HttpHeaderValueCollection_1<T>>;
            ctor fn New_0();
            ctor fn New_HttpHeaderKind1(headerKind: crate::System::Net::Http::Headers::HttpHeaderKind);
            inst fn Remove(name: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn SetValue<T>(name: __il::Gc<__il::Il2CppString>, value: T, toStringConverter: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryAddWithoutValidation_IEnumerable_1_1(name: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> bool = "TryAddWithoutValidation";
            inst fn TryAddWithoutValidation_Il2CppString0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>) -> bool = "TryAddWithoutValidation";
            inst fn TryCheckName(name: __il::Gc<__il::Il2CppString>, headerInfo: __il::ByRefMut<__il::Gc<crate::System::Net::Http::Headers::HeaderInfo>>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_HttpHeaderKind1(headerKind: crate::System::Net::Http::Headers::HttpHeaderKind) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Http+Headers+HttpHeaders+HeaderBucket")]
cordl_type! {
    #[il2cpp("System.Net.Http.Headers", "HttpHeaders/HeaderBucket", feature = "System+Net+Http+Headers+HttpHeaders+HeaderBucket")]
    class HttpHeaders_HeaderBucket: __il::Il2CppObject {
        fields {
            pub Parsed: __il::Gc<__il::Il2CppObject>,
            pub values: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub CustomToString: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(parsed: __il::Gc<__il::Il2CppObject>, converter: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>);
            inst fn ParsedToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(parsed: __il::Gc<__il::Il2CppObject>, converter: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_HasStringValues() -> bool;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            inst fn set_Values(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
