use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TimeZoneInfo")]
cordl_type! {
    #[il2cpp("System", "TimeZoneInfo", feature = "System+TimeZoneInfo")]
    class TimeZoneInfo: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::System::TimeZoneInfo>>,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _id: __il::Gc<__il::Il2CppString>,
            pub _displayName: __il::Gc<__il::Il2CppString>,
            pub _standardDisplayName: __il::Gc<__il::Il2CppString>,
            pub _daylightDisplayName: __il::Gc<__il::Il2CppString>,
            pub _baseUtcOffset: crate::System::TimeSpan,
            pub _supportsDaylightSavingTime: bool,
            pub _adjustmentRules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>>,
        }
        types {
            #[cfg(feature = "System+TimeZoneInfo+AdjustmentRule")]
            pub AdjustmentRule = crate::System::TimeZoneInfo_AdjustmentRule;
            #[cfg(feature = "System+TimeZoneInfo+CachedData")]
            pub CachedData = crate::System::TimeZoneInfo_CachedData;
            #[cfg(feature = "System+TimeZoneInfo+TZVersion")]
            pub TZVersion = crate::System::TimeZoneInfo_TZVersion;
            #[cfg(feature = "System+TimeZoneInfo+TZifHead")]
            pub TZifHead = crate::System::TimeZoneInfo_TZifHead;
            #[cfg(feature = "System+TimeZoneInfo+TZifType")]
            pub TZifType = crate::System::TimeZoneInfo_TZifType;
            #[cfg(feature = "System+TimeZoneInfo+TransitionTime")]
            pub TransitionTime = crate::System::TimeZoneInfo_TransitionTime;
        }
        methods {
            static fn CheckIsDst(startTime: crate::System::DateTime, _cordl_time: crate::System::DateTime, endTime: crate::System::DateTime, ignoreYearAdjustment: bool, rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>) -> bool;
            inst fn CompareAdjustmentRuleToDateTime(rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>, previousRule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>, dateTime: crate::System::DateTime, dateOnly: crate::System::DateTime, dateTimeisUtc: bool) -> i32;
            static fn CompareTimeZoneFile(filePath: __il::Gc<__il::Il2CppString>, buffer: __il::Gc<__il::Il2CppArray<u8>>, rawData: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn ConvertFromUtc(dateTime: crate::System::DateTime, daylightDelta: crate::System::TimeSpan, baseUtcOffsetDelta: crate::System::TimeSpan) -> crate::System::DateTime;
            static fn ConvertTimeToUtc(dateTime: crate::System::DateTime, flags: crate::System::TimeZoneInfoOptions) -> crate::System::DateTime;
            static fn ConvertTime_DateTime_TimeZoneInfo_TimeZoneInfo_TimeZoneInfoOptions0(dateTime: crate::System::DateTime, sourceTimeZone: __il::Gc<crate::System::TimeZoneInfo>, destinationTimeZone: __il::Gc<crate::System::TimeZoneInfo>, flags: crate::System::TimeZoneInfoOptions) -> crate::System::DateTime = "ConvertTime";
            static fn ConvertTime_TimeZoneInfo_CachedData1(dateTime: crate::System::DateTime, sourceTimeZone: __il::Gc<crate::System::TimeZoneInfo>, destinationTimeZone: __il::Gc<crate::System::TimeZoneInfo>, flags: crate::System::TimeZoneInfoOptions, cachedData: __il::Gc<crate::System::TimeZoneInfo_CachedData>) -> crate::System::DateTime = "ConvertTime";
            inst fn ConvertToFromUtc(dateTime: crate::System::DateTime, daylightDelta: crate::System::TimeSpan, baseUtcOffsetDelta: crate::System::TimeSpan, convertToUtc: bool) -> crate::System::DateTime;
            inst fn ConvertToUtc(dateTime: crate::System::DateTime, daylightDelta: crate::System::TimeSpan, baseUtcOffsetDelta: crate::System::TimeSpan) -> crate::System::DateTime;
            static fn ConvertUtcToTimeZone(ticks: i64, destinationTimeZone: __il::Gc<crate::System::TimeZoneInfo>, isAmbiguousLocalDst: __il::ByRefMut<bool>) -> crate::System::DateTime;
            static fn CreateAdjustmentRule(year: i32, data: __il::ByRefMut<__il::Gc<__il::Il2CppArray<i64>>>, names: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>>;
            static fn CreateCustomTimeZone_Il2CppString_Il2CppArray__cordl_bool1(id: __il::Gc<__il::Il2CppString>, baseUtcOffset: crate::System::TimeSpan, displayName: __il::Gc<__il::Il2CppString>, standardDisplayName: __il::Gc<__il::Il2CppString>, daylightDisplayName: __il::Gc<__il::Il2CppString>, adjustmentRules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>>, disableDaylightSavingTime: bool) -> __il::Gc<crate::System::TimeZoneInfo> = "CreateCustomTimeZone";
            static fn CreateCustomTimeZone_Il2CppString_TimeSpan_Il2CppString_Il2CppString0(id: __il::Gc<__il::Il2CppString>, baseUtcOffset: crate::System::TimeSpan, displayName: __il::Gc<__il::Il2CppString>, standardDisplayName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::TimeZoneInfo> = "CreateCustomTimeZone";
            static fn CreateLocalUnity() -> __il::Gc<crate::System::TimeZoneInfo>;
            static fn EnumerateFilesRecursively(path: __il::Gc<__il::Il2CppString>, condition: __il::Gc<crate::System::Predicate_1<__il::Gc<__il::Il2CppString>>>);
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TimeZoneInfo0(other: __il::Gc<crate::System::TimeZoneInfo>) -> bool = "Equals";
            static fn FindTimeZoneId(rawData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            static fn FindTimeZoneIdUsingReadLink(tzFilePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetAdjustmentRuleForTime_ByRefMut0(dateTime: crate::System::DateTime, ruleIndex: __il::ByRefMut<crate::System::Nullable_1<i32>>) -> __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule> = "GetAdjustmentRuleForTime";
            inst fn GetAdjustmentRuleForTime__cordl_bool_ByRefMut1(dateTime: crate::System::DateTime, dateTimeisUtc: bool, ruleIndex: __il::ByRefMut<crate::System::Nullable_1<i32>>) -> __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule> = "GetAdjustmentRuleForTime";
            inst fn GetAdjustmentRules() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>>;
            static fn GetDateTimeNowUtcOffsetFromUtc(_cordl_time: crate::System::DateTime, isAmbiguousLocalDst: __il::ByRefMut<bool>) -> crate::System::TimeSpan;
            inst fn GetDaylightSavingsEndOffsetFromUtc(baseUtcOffset: crate::System::TimeSpan, rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>) -> crate::System::TimeSpan;
            inst fn GetDaylightSavingsStartOffsetFromUtc(baseUtcOffset: crate::System::TimeSpan, rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>, ruleIndex: crate::System::Nullable_1<i32>) -> crate::System::TimeSpan;
            inst fn GetDaylightTime(year: i32, rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>, ruleIndex: crate::System::Nullable_1<i32>) -> crate::System::Globalization::DaylightTimeStruct;
            static fn GetDirectoryEntryFullPath(dirent: __il::ByRefMut<crate::GlobalNamespace::Interop_Sys_DirectoryEntry>, currentPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetIsAmbiguousTime(_cordl_time: crate::System::DateTime, rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>, daylightTime: crate::System::Globalization::DaylightTimeStruct) -> bool;
            static fn GetIsDaylightSavings(_cordl_time: crate::System::DateTime, rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>, daylightTime: crate::System::Globalization::DaylightTimeStruct, flags: crate::System::TimeZoneInfoOptions) -> bool;
            static fn GetIsDaylightSavingsFromUtc(_cordl_time: crate::System::DateTime, year: i32, utc: crate::System::TimeSpan, rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>, ruleIndex: crate::System::Nullable_1<i32>, isAmbiguousLocalDst: __il::ByRefMut<bool>, zone: __il::Gc<crate::System::TimeZoneInfo>) -> bool;
            static fn GetIsInvalidTime(_cordl_time: crate::System::DateTime, rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>, daylightTime: crate::System::Globalization::DaylightTimeStruct) -> bool;
            static fn GetLocalTimeZone(cachedData: __il::Gc<crate::System::TimeZoneInfo_CachedData>) -> __il::Gc<crate::System::TimeZoneInfo>;
            static fn GetLocalTimeZoneFromTzFile() -> __il::Gc<crate::System::TimeZoneInfo>;
            static fn GetLocalUtcOffset(dateTime: crate::System::DateTime, flags: crate::System::TimeZoneInfoOptions) -> crate::System::TimeSpan;
            inst fn GetPreviousAdjustmentRule(rule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>, ruleIndex: crate::System::Nullable_1<i32>) -> __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>;
            static fn GetTimeZoneDirectory() -> __il::Gc<__il::Il2CppString>;
            static fn GetTimeZoneDirectoryUnity() -> __il::Gc<__il::Il2CppString>;
            static fn GetTimeZoneFromTzData(rawData: __il::Gc<__il::Il2CppArray<u8>>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::TimeZoneInfo>;
            static fn GetTzEnvironmentVariable() -> __il::Gc<__il::Il2CppString>;
            static fn GetUtcOffsetFromUtc_ByRefMut1(_cordl_time: crate::System::DateTime, zone: __il::Gc<crate::System::TimeZoneInfo>, isDaylightSavings: __il::ByRefMut<bool>) -> crate::System::TimeSpan = "GetUtcOffsetFromUtc";
            static fn GetUtcOffsetFromUtc_ByRefMut_ByRefMut2(_cordl_time: crate::System::DateTime, zone: __il::Gc<crate::System::TimeZoneInfo>, isDaylightSavings: __il::ByRefMut<bool>, isAmbiguousLocalDst: __il::ByRefMut<bool>) -> crate::System::TimeSpan = "GetUtcOffsetFromUtc";
            static fn GetUtcOffsetFromUtc_DateTime_TimeZoneInfo0(_cordl_time: crate::System::DateTime, zone: __il::Gc<crate::System::TimeZoneInfo>) -> crate::System::TimeSpan = "GetUtcOffsetFromUtc";
            inst fn GetUtcOffset_DateTime0(dateTime: crate::System::DateTime) -> crate::System::TimeSpan = "GetUtcOffset";
            inst fn GetUtcOffset_DateTime_TimeZoneInfoOptions1(dateTime: crate::System::DateTime, flags: crate::System::TimeZoneInfoOptions) -> crate::System::TimeSpan = "GetUtcOffset";
            inst fn GetUtcOffset_DateTime_TimeZoneInfoOptions_TimeZoneInfo_CachedData2(dateTime: crate::System::DateTime, flags: crate::System::TimeZoneInfoOptions, cachedData: __il::Gc<crate::System::TimeZoneInfo_CachedData>) -> crate::System::TimeSpan = "GetUtcOffset";
            static fn GetUtcOffset_DateTime_TimeZoneInfo_TimeZoneInfoOptions3(_cordl_time: crate::System::DateTime, zone: __il::Gc<crate::System::TimeZoneInfo>, flags: crate::System::TimeZoneInfoOptions) -> crate::System::TimeSpan = "GetUtcOffset";
            static fn GetUtcOffset_TimeSpan_TimeZoneInfo_AdjustmentRule4(baseUtcOffset: crate::System::TimeSpan, adjustmentRule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>) -> crate::System::TimeSpan = "GetUtcOffset";
            inst fn HasSameRules(other: __il::Gc<crate::System::TimeZoneInfo>) -> bool;
            static fn IsValidAdjustmentRuleOffest(baseUtcOffset: crate::System::TimeSpan, adjustmentRule: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>) -> bool;
            ctor fn New_3();
            ctor fn New_Il2CppArray_Il2CppString__cordl_bool0(data: __il::Gc<__il::Il2CppArray<u8>>, id: __il::Gc<__il::Il2CppString>, dstDisabled: bool);
            ctor fn New_Il2CppString_TimeSpan_Il2CppString_Il2CppString_Il2CppString_Il2CppArray__cordl_bool1(id: __il::Gc<__il::Il2CppString>, baseUtcOffset: crate::System::TimeSpan, displayName: __il::Gc<__il::Il2CppString>, standardDisplayName: __il::Gc<__il::Il2CppString>, daylightDisplayName: __il::Gc<__il::Il2CppString>, adjustmentRules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>>, disableDaylightSavingTime: bool);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            static fn NormalizeAdjustmentRuleOffset(baseUtcOffset: crate::System::TimeSpan, adjustmentRule: __il::ByRefMut<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>);
            static fn ParseTimeOfDay(_cordl_time: __il::Gc<__il::Il2CppString>) -> crate::System::DateTime;
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            static fn TZif_CalculateTransitionOffsetFromBase(transitionOffset: crate::System::TimeSpan, timeZoneBaseUtcOffset: crate::System::TimeSpan) -> crate::System::TimeSpan;
            static fn TZif_CreateAdjustmentRuleForPosixFormat(posixFormat: __il::Gc<__il::Il2CppString>, startTransitionDate: crate::System::DateTime, timeZoneBaseUtcOffset: crate::System::TimeSpan) -> __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>;
            static fn TZif_CreateTransitionTimeFromPosixRule(date: __il::Gc<__il::Il2CppString>, _cordl_time: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::System::TimeZoneInfo_TransitionTime>;
            static fn TZif_GenerateAdjustmentRule(index: __il::ByRefMut<i32>, timeZoneBaseUtcOffset: crate::System::TimeSpan, rulesList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>>, dts: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, typeOfLocalTime: __il::Gc<__il::Il2CppArray<u8>>, transitionTypes: __il::Gc<__il::Il2CppArray<crate::System::TimeZoneInfo_TZifType>>, StandardTime: __il::Gc<__il::Il2CppArray<bool>>, GmtTime: __il::Gc<__il::Il2CppArray<bool>>, futureTransitionsPosixFormat: __il::Gc<__il::Il2CppString>);
            static fn TZif_GenerateAdjustmentRules(rules: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>>>, baseUtcOffset: crate::System::TimeSpan, dts: __il::Gc<__il::Il2CppArray<crate::System::DateTime>>, typeOfLocalTime: __il::Gc<__il::Il2CppArray<u8>>, transitionType: __il::Gc<__il::Il2CppArray<crate::System::TimeZoneInfo_TZifType>>, StandardTime: __il::Gc<__il::Il2CppArray<bool>>, GmtTime: __il::Gc<__il::Il2CppArray<bool>>, futureTransitionsPosixFormat: __il::Gc<__il::Il2CppString>);
            static fn TZif_GetEarlyDateTransitionType(transitionTypes: __il::Gc<__il::Il2CppArray<crate::System::TimeZoneInfo_TZifType>>) -> crate::System::TimeZoneInfo_TZifType;
            static fn TZif_GetZoneAbbreviation(zoneAbbreviations: __il::Gc<__il::Il2CppString>, index: i32) -> __il::Gc<__il::Il2CppString>;
            static fn TZif_ParseJulianDay(date: __il::Gc<__il::Il2CppString>, month: __il::ByRefMut<i32>, day: __il::ByRefMut<i32>);
            static fn TZif_ParseMDateRule(dateRule: __il::Gc<__il::Il2CppString>, month: __il::ByRefMut<i32>, week: __il::ByRefMut<i32>, dayOfWeek: __il::ByRefMut<crate::System::DayOfWeek>) -> bool;
            static fn TZif_ParseOffsetString(offset: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::System::TimeSpan>;
            static fn TZif_ParsePosixDate(posixFormat: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString>;
            static fn TZif_ParsePosixDateTime(posixFormat: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>, date: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, _cordl_time: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn TZif_ParsePosixFormat(posixFormat: __il::Gc<__il::Il2CppString>, standardName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, standardOffset: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, daylightSavingsName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, daylightSavingsOffset: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, start: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, startTime: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, end: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, endTime: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn TZif_ParsePosixName(posixFormat: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString>;
            static fn TZif_ParsePosixOffset(posixFormat: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString>;
            static fn TZif_ParsePosixString(posixFormat: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>, breakCondition: __il::Gc<crate::System::Func_2<__il::Il2CppChar, bool>>) -> __il::Gc<__il::Il2CppString>;
            static fn TZif_ParsePosixTime(posixFormat: __il::Gc<__il::Il2CppString>, index: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppString>;
            static fn TZif_ParseRaw(data: __il::Gc<__il::Il2CppArray<u8>>, t: __il::ByRefMut<crate::System::TimeZoneInfo_TZifHead>, dts: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::DateTime>>>, typeOfLocalTime: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, transitionType: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::TimeZoneInfo_TZifType>>>, zoneAbbreviations: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, StandardTime: __il::ByRefMut<__il::Gc<__il::Il2CppArray<bool>>>, GmtTime: __il::ByRefMut<__il::Gc<__il::Il2CppArray<bool>>>, futureTransitionsPosixFormat: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn TZif_ToInt32(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> i32;
            static fn TZif_ToInt64(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32) -> i64;
            static fn TZif_ToUnixTime(value: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, version: crate::System::TimeZoneInfo_TZVersion) -> i64;
            static fn TZif_UnixTimeToDateTime(unixTime: i64) -> crate::System::DateTime;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn TransitionTimeToDateTime(year: i32, transitionTime: crate::System::TimeZoneInfo_TransitionTime) -> crate::System::DateTime;
            static fn TryGetLocalTzFile(rawData: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, id: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn TryLoadTzFile(tzFilePath: __il::Gc<__il::Il2CppString>, rawData: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, id: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn UtcOffsetOutOfRange(offset: crate::System::TimeSpan) -> bool;
            static fn ValidateTimeZoneInfo(id: __il::Gc<__il::Il2CppString>, baseUtcOffset: crate::System::TimeSpan, adjustmentRules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>>, adjustmentRulesSupportDst: __il::ByRefMut<bool>);
            inst fn _ctor_3() = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppString__cordl_bool0(data: __il::Gc<__il::Il2CppArray<u8>>, id: __il::Gc<__il::Il2CppString>, dstDisabled: bool) = ".ctor";
            inst fn _ctor_Il2CppString_TimeSpan_Il2CppString_Il2CppString_Il2CppString_Il2CppArray__cordl_bool1(id: __il::Gc<__il::Il2CppString>, baseUtcOffset: crate::System::TimeSpan, displayName: __il::Gc<__il::Il2CppString>, standardDisplayName: __il::Gc<__il::Il2CppString>, daylightDisplayName: __il::Gc<__il::Il2CppString>, adjustmentRules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>>, disableDaylightSavingTime: bool) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_BaseUtcOffset() -> crate::System::TimeSpan;
            inst fn get_DaylightName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DisplayName() -> __il::Gc<__il::Il2CppString>;
            static fn get_Local() -> __il::Gc<crate::System::TimeZoneInfo>;
            inst fn get_StandardName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_SupportsDaylightSavingTime() -> bool;
            static fn get_Utc() -> __il::Gc<crate::System::TimeZoneInfo>;
        }
    }
}
#[cfg(feature = "cordl_class_System+TimeZoneInfo+AdjustmentRule")]
cordl_type! {
    #[il2cpp("System", "TimeZoneInfo/AdjustmentRule", feature = "System+TimeZoneInfo+AdjustmentRule")]
    class TimeZoneInfo_AdjustmentRule: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>>,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _dateStart: crate::System::DateTime,
            pub _dateEnd: crate::System::DateTime,
            pub _daylightDelta: crate::System::TimeSpan,
            pub _daylightTransitionStart: crate::System::TimeZoneInfo_TransitionTime,
            pub _daylightTransitionEnd: crate::System::TimeZoneInfo_TransitionTime,
            pub _baseUtcOffsetDelta: crate::System::TimeSpan,
            pub _noDaylightTransitions: bool,
        }
        methods {
            static fn CreateAdjustmentRule_DateTime_DateTime_TimeSpan_TimeZoneInfo_TransitionTime_TimeZoneInfo_TransitionTime0(dateStart: crate::System::DateTime, dateEnd: crate::System::DateTime, daylightDelta: crate::System::TimeSpan, daylightTransitionStart: crate::System::TimeZoneInfo_TransitionTime, daylightTransitionEnd: crate::System::TimeZoneInfo_TransitionTime) -> __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule> = "CreateAdjustmentRule";
            static fn CreateAdjustmentRule_TimeSpan__cordl_bool1(dateStart: crate::System::DateTime, dateEnd: crate::System::DateTime, daylightDelta: crate::System::TimeSpan, daylightTransitionStart: crate::System::TimeZoneInfo_TransitionTime, daylightTransitionEnd: crate::System::TimeZoneInfo_TransitionTime, baseUtcOffsetDelta: crate::System::TimeSpan, noDaylightTransitions: bool) -> __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule> = "CreateAdjustmentRule";
            inst fn Equals(other: __il::Gc<crate::System::TimeZoneInfo_AdjustmentRule>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsEndDateMarkerForEndOfYear() -> bool;
            inst fn IsStartDateMarkerForBeginningOfYear() -> bool;
            ctor fn New_2();
            ctor fn New_DateTime_DateTime_TimeSpan_TimeZoneInfo_TransitionTime_TimeZoneInfo_TransitionTime_TimeSpan__cordl_bool0(dateStart: crate::System::DateTime, dateEnd: crate::System::DateTime, daylightDelta: crate::System::TimeSpan, daylightTransitionStart: crate::System::TimeZoneInfo_TransitionTime, daylightTransitionEnd: crate::System::TimeZoneInfo_TransitionTime, baseUtcOffsetDelta: crate::System::TimeSpan, noDaylightTransitions: bool);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            static fn ValidateAdjustmentRule(dateStart: crate::System::DateTime, dateEnd: crate::System::DateTime, daylightDelta: crate::System::TimeSpan, daylightTransitionStart: crate::System::TimeZoneInfo_TransitionTime, daylightTransitionEnd: crate::System::TimeZoneInfo_TransitionTime, noDaylightTransitions: bool);
            inst fn _ctor_2() = ".ctor";
            inst fn _ctor_DateTime_DateTime_TimeSpan_TimeZoneInfo_TransitionTime_TimeZoneInfo_TransitionTime_TimeSpan__cordl_bool0(dateStart: crate::System::DateTime, dateEnd: crate::System::DateTime, daylightDelta: crate::System::TimeSpan, daylightTransitionStart: crate::System::TimeZoneInfo_TransitionTime, daylightTransitionEnd: crate::System::TimeZoneInfo_TransitionTime, baseUtcOffsetDelta: crate::System::TimeSpan, noDaylightTransitions: bool) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_BaseUtcOffsetDelta() -> crate::System::TimeSpan;
            inst fn get_DateEnd() -> crate::System::DateTime;
            inst fn get_DateStart() -> crate::System::DateTime;
            inst fn get_DaylightDelta() -> crate::System::TimeSpan;
            inst fn get_DaylightTransitionEnd() -> crate::System::TimeZoneInfo_TransitionTime;
            inst fn get_DaylightTransitionStart() -> crate::System::TimeZoneInfo_TransitionTime;
            inst fn get_HasDaylightSaving() -> bool;
            inst fn get_NoDaylightTransitions() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+TimeZoneInfo+CachedData")]
cordl_type! {
    #[il2cpp("System", "TimeZoneInfo/CachedData", feature = "System+TimeZoneInfo+CachedData")]
    class TimeZoneInfo_CachedData: __il::Il2CppObject {
        fields {
            pub _localTimeZone: __il::Gc<crate::System::TimeZoneInfo>,
        }
        methods {
            inst fn CreateLocal() -> __il::Gc<crate::System::TimeZoneInfo>;
            inst fn GetCorrespondingKind(timeZone: __il::Gc<crate::System::TimeZoneInfo>) -> crate::System::DateTimeKind;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Local() -> __il::Gc<crate::System::TimeZoneInfo>;
        }
    }
}
#[cfg(feature = "cordl_class_System+TimeZoneInfo+TZVersion")]
cordl_type! {
    #[il2cpp("System", "TimeZoneInfo/TZVersion")]
    enum TimeZoneInfo_TZVersion: u8 {
        V1 = 0u8,
        V2 = 1u8,
        V3 = 2u8,
    }
}
#[cfg(feature = "cordl_class_System+TimeZoneInfo+TZifHead")]
cordl_type! {
    #[il2cpp("System", "TimeZoneInfo/TZifHead", feature = "System+TimeZoneInfo+TZifHead")]
    struct TimeZoneInfo_TZifHead {
        fields {
            pub Magic: u32,
            pub Version: crate::System::TimeZoneInfo_TZVersion,
            pub IsGmtCount: u32,
            pub IsStdCount: u32,
            pub LeapCount: u32,
            pub TimeCount: u32,
            pub TypeCount: u32,
            pub CharCount: u32,
        }
        methods {
            inst fn _ctor(data: __il::Gc<__il::Il2CppArray<u8>>, index: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+TimeZoneInfo+TZifType")]
cordl_type! {
    #[il2cpp("System", "TimeZoneInfo/TZifType", feature = "System+TimeZoneInfo+TZifType")]
    struct TimeZoneInfo_TZifType {
        fields {
            pub UtcOffset: crate::System::TimeSpan,
            pub IsDst: bool,
            pub AbbreviationIndex: u8,
        }
        methods {
            inst fn _ctor(data: __il::Gc<__il::Il2CppArray<u8>>, index: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+TimeZoneInfo+TransitionTime")]
cordl_type! {
    #[il2cpp("System", "TimeZoneInfo/TransitionTime", feature = "System+TimeZoneInfo+TransitionTime")]
    struct TimeZoneInfo_TransitionTime {
        implements {
            crate::System::IEquatable_1<crate::System::TimeZoneInfo_TransitionTime>,
            crate::System::Runtime::Serialization::IDeserializationCallback,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _timeOfDay: crate::System::DateTime,
            pub _month: u8,
            pub _week: u8,
            pub _day: u8,
            pub _dayOfWeek: crate::System::DayOfWeek,
            pub _isFixedDateRule: bool,
        }
        methods {
            static fn CreateFixedDateRule(timeOfDay: crate::System::DateTime, month: i32, day: i32) -> crate::System::TimeZoneInfo_TransitionTime;
            static fn CreateFloatingDateRule(timeOfDay: crate::System::DateTime, month: i32, week: i32, dayOfWeek: crate::System::DayOfWeek) -> crate::System::TimeZoneInfo_TransitionTime;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TimeZoneInfo_TransitionTime1(other: crate::System::TimeZoneInfo_TransitionTime) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn System_Runtime_Serialization_IDeserializationCallback_OnDeserialization(sender: __il::Gc<__il::Il2CppObject>) = "System.Runtime.Serialization.IDeserializationCallback.OnDeserialization";
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            static fn ValidateTransitionTime(timeOfDay: crate::System::DateTime, month: i32, week: i32, day: i32, dayOfWeek: crate::System::DayOfWeek);
            inst fn _ctor_DateTime_i32_i32_i32_DayOfWeek__cordl_bool0(timeOfDay: crate::System::DateTime, month: i32, week: i32, day: i32, dayOfWeek: crate::System::DayOfWeek, isFixedDateRule: bool) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Day() -> i32;
            inst fn get_DayOfWeek() -> crate::System::DayOfWeek;
            inst fn get_IsFixedDateRule() -> bool;
            inst fn get_Month() -> i32;
            inst fn get_TimeOfDay() -> crate::System::DateTime;
            inst fn get_Week() -> i32;
            static fn op_Inequality(t1: crate::System::TimeZoneInfo_TransitionTime, t2: crate::System::TimeZoneInfo_TransitionTime) -> bool;
        }
    }
}
