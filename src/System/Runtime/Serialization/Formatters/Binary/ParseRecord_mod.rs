#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ParseRecord")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct ParseRecord {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub PRparseTypeEnum:
        crate::System::Runtime::Serialization::Formatters::Binary::InternalParseTypeE,
    pub PRobjectTypeEnum:
        crate::System::Runtime::Serialization::Formatters::Binary::InternalObjectTypeE,
    pub PRarrayTypeEnum:
        crate::System::Runtime::Serialization::Formatters::Binary::InternalArrayTypeE,
    pub PRmemberTypeEnum:
        crate::System::Runtime::Serialization::Formatters::Binary::InternalMemberTypeE,
    pub PRmemberValueEnum:
        crate::System::Runtime::Serialization::Formatters::Binary::InternalMemberValueE,
    pub PRobjectPositionEnum:
        crate::System::Runtime::Serialization::Formatters::Binary::InternalObjectPositionE,
    pub PRname: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub PRvalue: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub PRvarValue: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    pub PRkeyDt: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub PRdtType: quest_hook::libil2cpp::Gc<crate::System::Type>,
    pub PRdtTypeCode:
        crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE,
    pub PRisEnum: bool,
    pub PRobjectId: i64,
    pub PRidRef: i64,
    pub PRarrayElementTypeString: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub PRarrayElementType: quest_hook::libil2cpp::Gc<crate::System::Type>,
    pub PRisArrayVariant: bool,
    pub PRarrayElementTypeCode:
        crate::System::Runtime::Serialization::Formatters::Binary::InternalPrimitiveTypeE,
    pub PRrank: i32,
    pub PRlengthA: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    pub PRpositionA: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    pub PRlowerBoundA: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    pub PRupperBoundA: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    pub PRindexMap: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    pub PRmemberIndex: i32,
    pub PRlinearlength: i32,
    pub PRrectangularMap: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<i32>>,
    pub PRisLowerBound: bool,
    pub PRtopId: i64,
    pub PRheaderId: i64,
    pub PRobjectInfo: quest_hook::libil2cpp::Gc<
        crate::System::Runtime::Serialization::Formatters::Binary::ReadObjectInfo,
    >,
    pub PRisValueTypeFixup: bool,
    pub PRnewObj: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    pub PRobjectA: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        >,
    >,
    pub PRprimitiveArray: quest_hook::libil2cpp::Gc<
        crate::System::Runtime::Serialization::Formatters::Binary::PrimitiveArray,
    >,
    pub PRisRegistered: bool,
    pub PRmemberData: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
        >,
    >,
    pub PRsi: quest_hook::libil2cpp::Gc<crate::System::Runtime::Serialization::SerializationInfo>,
    pub PRnullCount: i32,
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ParseRecord")]
unsafe impl quest_hook::libil2cpp::Type
    for crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord
{
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System.Runtime.Serialization.Formatters.Binary";
    const CLASS_NAME: &'static str = "ParseRecord";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find(
                "System.Runtime.Serialization.Formatters.Binary",
                "ParseRecord",
            )
            .unwrap_or_else(|| {
                panic!(
                    "Class {}.{} not found",
                    "System.Runtime.Serialization.Formatters.Binary", "ParseRecord"
                )
            })
        })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class()
            .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(feature = "System+Runtime+Serialization+Formatters+Binary+ParseRecord")]
impl std::ops::Deref for crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+Runtime+Serialization+Formatters+Binary+ParseRecord")]
impl std::ops::DerefMut for crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+Runtime+Serialization+Formatters+Binary+ParseRecord")]
impl crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord {
    pub fn Init(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>("Init")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Init",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ParseRecord")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord
{
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+Formatters+Binary+ParseRecord")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject>
    for crate::System::Runtime::Serialization::Formatters::Binary::ParseRecord
{
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
