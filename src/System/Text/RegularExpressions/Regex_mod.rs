use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+Regex")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "Regex", feature = "System+Text+RegularExpressions+Regex")]
    class Regex: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub internalMatchTimeout: crate::System::TimeSpan,
            pub pattern: __il::Gc<__il::Il2CppString>,
            pub roptions: crate::System::Text::RegularExpressions::RegexOptions,
            pub factory: __il::Gc<crate::System::Text::RegularExpressions::RegexRunnerFactory>,
            pub caps: __il::Gc<crate::System::Collections::Hashtable>,
            pub capnames: __il::Gc<crate::System::Collections::Hashtable>,
            pub capslist: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub capsize: i32,
            pub _runnerref: __il::Gc<crate::System::Text::RegularExpressions::ExclusiveReference>,
            pub _replref: __il::Gc<crate::System::WeakReference_1<__il::Gc<crate::System::Text::RegularExpressions::RegexReplacement>>>,
            pub _code: __il::Gc<crate::System::Text::RegularExpressions::RegexCode>,
            pub _refsInitialized: bool,
        }
        consts {
            CacheDictionarySwitchLimit: i32 = 10i32;
            DefaultMatchTimeout_ConfigKeyName: &'static str = "REGEX_DEFAULT_MATCH_TIMEOUT";
            MaxOptionShift: i32 = 10i32;
        }
        types {
            #[cfg(feature = "System+Text+RegularExpressions+Regex+CachedCodeEntry")]
            pub CachedCodeEntry = crate::System::Text::RegularExpressions::Regex_CachedCodeEntry;
            #[cfg(feature = "System+Text+RegularExpressions+Regex+CachedCodeEntryKey")]
            pub CachedCodeEntryKey = crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey;
        }
        methods {
            inst fn FillCacheDictionary();
            inst fn GetCachedCode(key: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey, isToAdd: bool) -> __il::Gc<crate::System::Text::RegularExpressions::Regex_CachedCodeEntry>;
            inst fn GetCachedCodeEntryInternal(key: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey, isToAdd: bool) -> __il::Gc<crate::System::Text::RegularExpressions::Regex_CachedCodeEntry>;
            inst fn GroupNameFromNumber(i: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GroupNumberFromName(name: __il::Gc<__il::Il2CppString>) -> i32;
            static fn InitDefaultMatchTimeout() -> crate::System::TimeSpan;
            inst fn InitializeReferences();
            static fn IsMatch_Il2CppString0(input: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>) -> bool = "IsMatch";
            inst fn IsMatch_Il2CppString2(input: __il::Gc<__il::Il2CppString>) -> bool = "IsMatch";
            static fn IsMatch_Il2CppString_RegexOptions_TimeSpan1(input: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>, options: crate::System::Text::RegularExpressions::RegexOptions, matchTimeout: crate::System::TimeSpan) -> bool = "IsMatch";
            inst fn IsMatch_i32_3(input: __il::Gc<__il::Il2CppString>, startat: i32) -> bool = "IsMatch";
            static fn LookupCachedAndPromote(key: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey) -> __il::Gc<crate::System::Text::RegularExpressions::Regex_CachedCodeEntry>;
            static fn Match_Il2CppString0(input: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::RegularExpressions::Match> = "Match";
            inst fn Match_Il2CppString2(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::RegularExpressions::Match> = "Match";
            static fn Match_Il2CppString_RegexOptions_TimeSpan1(input: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>, options: crate::System::Text::RegularExpressions::RegexOptions, matchTimeout: crate::System::TimeSpan) -> __il::Gc<crate::System::Text::RegularExpressions::Match> = "Match";
            inst fn Match_i32_3(input: __il::Gc<__il::Il2CppString>, startat: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Match> = "Match";
            inst fn Matches_Il2CppString0(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::RegularExpressions::MatchCollection> = "Matches";
            inst fn Matches_i32_1(input: __il::Gc<__il::Il2CppString>, startat: i32) -> __il::Gc<crate::System::Text::RegularExpressions::MatchCollection> = "Matches";
            ctor fn New_0();
            ctor fn New_Il2CppString1(pattern: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_RegexOptions2(pattern: __il::Gc<__il::Il2CppString>, options: crate::System::Text::RegularExpressions::RegexOptions);
            ctor fn New_Il2CppString_RegexOptions_TimeSpan__cordl_bool3(pattern: __il::Gc<__il::Il2CppString>, options: crate::System::Text::RegularExpressions::RegexOptions, matchTimeout: crate::System::TimeSpan, addToCache: bool);
            static fn Replace_Il2CppString0(input: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>, replacement: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Replace";
            inst fn Replace_Il2CppString_Il2CppString3(input: __il::Gc<__il::Il2CppString>, replacement: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Replace";
            static fn Replace_Il2CppString_RegexOptions1(input: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>, replacement: __il::Gc<__il::Il2CppString>, options: crate::System::Text::RegularExpressions::RegexOptions) -> __il::Gc<__il::Il2CppString> = "Replace";
            static fn Replace_Il2CppString_RegexOptions_TimeSpan2(input: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>, replacement: __il::Gc<__il::Il2CppString>, options: crate::System::Text::RegularExpressions::RegexOptions, matchTimeout: crate::System::TimeSpan) -> __il::Gc<__il::Il2CppString> = "Replace";
            inst fn Replace_i32_i32_4(input: __il::Gc<__il::Il2CppString>, replacement: __il::Gc<__il::Il2CppString>, count: i32, startat: i32) -> __il::Gc<__il::Il2CppString> = "Replace";
            inst fn Run(quick: bool, prevlen: i32, input: __il::Gc<__il::Il2CppString>, beginning: i32, length: i32, startat: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Match>;
            inst fn Split_Il2CppString0(input: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "Split";
            inst fn Split_Il2CppString_i32_i32_1(input: __il::Gc<__il::Il2CppString>, count: i32, startat: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "Split";
            static fn Split_Regex_Il2CppString_i32_i32_2(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, input: __il::Gc<__il::Il2CppString>, count: i32, startat: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>> = "Split";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(si: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TryGetCacheValue(key: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey, entry: __il::ByRefMut<__il::Gc<crate::System::Text::RegularExpressions::Regex_CachedCodeEntry>>) -> bool;
            static fn TryGetCacheValueSmall(key: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey, entry: __il::ByRefMut<__il::Gc<crate::System::Text::RegularExpressions::Regex_CachedCodeEntry>>) -> bool;
            inst fn UseOptionInvariant() -> bool;
            inst fn UseOptionR() -> bool;
            static fn ValidateMatchTimeout(matchTimeout: crate::System::TimeSpan);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(pattern: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_RegexOptions2(pattern: __il::Gc<__il::Il2CppString>, options: crate::System::Text::RegularExpressions::RegexOptions) = ".ctor";
            inst fn _ctor_Il2CppString_RegexOptions_TimeSpan__cordl_bool3(pattern: __il::Gc<__il::Il2CppString>, options: crate::System::Text::RegularExpressions::RegexOptions, matchTimeout: crate::System::TimeSpan, addToCache: bool) = ".ctor";
            inst fn get_Options() -> crate::System::Text::RegularExpressions::RegexOptions;
            inst fn get_RightToLeft() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+Regex+CachedCodeEntry")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "Regex/CachedCodeEntry", feature = "System+Text+RegularExpressions+Regex+CachedCodeEntry")]
    class Regex_CachedCodeEntry: __il::Il2CppObject {
        fields {
            pub Next: __il::Gc<crate::System::Text::RegularExpressions::Regex_CachedCodeEntry>,
            pub Previous: __il::Gc<crate::System::Text::RegularExpressions::Regex_CachedCodeEntry>,
            pub Key: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey,
            pub Code: __il::Gc<crate::System::Text::RegularExpressions::RegexCode>,
            pub Caps: __il::Gc<crate::System::Collections::Hashtable>,
            pub Capnames: __il::Gc<crate::System::Collections::Hashtable>,
            pub Capslist: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub Capsize: i32,
            pub Runnerref: __il::Gc<crate::System::Text::RegularExpressions::ExclusiveReference>,
            pub ReplRef: __il::Gc<crate::System::WeakReference_1<__il::Gc<crate::System::Text::RegularExpressions::RegexReplacement>>>,
        }
        methods {
            ctor fn New(key: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey, capnames: __il::Gc<crate::System::Collections::Hashtable>, capslist: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, code: __il::Gc<crate::System::Text::RegularExpressions::RegexCode>, caps: __il::Gc<crate::System::Collections::Hashtable>, capsize: i32, runner: __il::Gc<crate::System::Text::RegularExpressions::ExclusiveReference>, replref: __il::Gc<crate::System::WeakReference_1<__il::Gc<crate::System::Text::RegularExpressions::RegexReplacement>>>);
            inst fn _ctor(key: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey, capnames: __il::Gc<crate::System::Collections::Hashtable>, capslist: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, code: __il::Gc<crate::System::Text::RegularExpressions::RegexCode>, caps: __il::Gc<crate::System::Collections::Hashtable>, capsize: i32, runner: __il::Gc<crate::System::Text::RegularExpressions::ExclusiveReference>, replref: __il::Gc<crate::System::WeakReference_1<__il::Gc<crate::System::Text::RegularExpressions::RegexReplacement>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+Regex+CachedCodeEntryKey")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "Regex/CachedCodeEntryKey", feature = "System+Text+RegularExpressions+Regex+CachedCodeEntryKey")]
    struct Regex_CachedCodeEntryKey {
        implements {
            crate::System::IEquatable_1<crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey>,
        }
        fields {
            pub _options: crate::System::Text::RegularExpressions::RegexOptions,
            pub _cultureKey: __il::Gc<__il::Il2CppString>,
            pub _pattern: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Regex_CachedCodeEntryKey1(other: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(options: crate::System::Text::RegularExpressions::RegexOptions, cultureKey: __il::Gc<__il::Il2CppString>, pattern: __il::Gc<__il::Il2CppString>) = ".ctor";
            static fn op_Equality(left: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey, right: crate::System::Text::RegularExpressions::Regex_CachedCodeEntryKey) -> bool;
        }
    }
}
