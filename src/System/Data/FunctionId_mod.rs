#[cfg(feature = "cordl_class_System+Data+FunctionId")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Copy", derive(Copy))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[cfg_attr(feature = "derive_Eq", derive(Eq))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[repr(i32)]
pub enum FunctionId {
    #[cfg_attr(feature = "derive_Default", default)]
    Abs = 26i32,
    Acos = 27i32,
    Ascii = 0i32,
    Avg = 31i32,
    Char = 1i32,
    Charindex = 2i32,
    Convert = 20i32,
    Count = 34i32,
    DateTimeOffset = 38i32,
    Difference = 3i32,
    Iif = 19i32,
    In = 28i32,
    IsNull = 18i32,
    LTrim = 6i32,
    Len = 4i32,
    Lower = 5i32,
    Max = 33i32,
    Min = 32i32,
    Patindex = 7i32,
    RTrim = 11i32,
    Replicate = 8i32,
    Reverse = 9i32,
    Right = 10i32,
    Soundex = 12i32,
    Space = 13i32,
    StDev = 35i32,
    Str = 14i32,
    Stuff = 15i32,
    Substring = 16i32,
    Sum = 30i32,
    Trim = 29i32,
    Upper = 17i32,
    Var = 37i32,
    cBool = 22i32,
    cDate = 23i32,
    cDbl = 24i32,
    cInt = 21i32,
    cStr = 25i32,
    none = -1i32,
}
#[cfg(feature = "cordl_class_System+Data+FunctionId")]
unsafe impl quest_hook::libil2cpp::Type for crate::System::Data::FunctionId {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "System.Data";
    const CLASS_NAME: &'static str = "FunctionId";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("System.Data", "FunctionId")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "System.Data", "FunctionId"))
        })
    }
    fn matches_value_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref()
            && ty
                .class()
                .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        !ty.is_ref()
            && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.is_ref() && <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
}
#[cfg(feature = "cordl_class_System+Data+FunctionId")]
unsafe impl quest_hook::libil2cpp::Argument for crate::System::Data::FunctionId {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_argument(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn invokable(&mut self) -> *mut ::std::ffi::c_void {
        self as *mut Self as *mut ::std::ffi::c_void
    }
}
#[cfg(feature = "cordl_class_System+Data+FunctionId")]
unsafe impl quest_hook::libil2cpp::Parameter for crate::System::Data::FunctionId {
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_value_parameter(ty)
    }
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        <Self as quest_hook::libil2cpp::Type>::class()
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Parameter>::Actual) -> Self {
        actual
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Parameter>::Actual {
        self
    }
}
#[cfg(feature = "cordl_class_System+Data+FunctionId")]
unsafe impl quest_hook::libil2cpp::Returned for crate::System::Data::FunctionId {
    type Type = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_returned(ty)
    }
    fn from_object(object: Option<&mut quest_hook::libil2cpp::Il2CppObject>) -> Self {
        unsafe {
            quest_hook::libil2cpp::raw::unbox(quest_hook::libil2cpp::WrapRaw::raw(object.unwrap()))
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+FunctionId")]
unsafe impl quest_hook::libil2cpp::Return for crate::System::Data::FunctionId {
    type Actual = Self;
    fn matches(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_return(ty)
    }
    fn into_actual(self) -> <Self as quest_hook::libil2cpp::Return>::Actual {
        self
    }
    fn from_actual(actual: <Self as quest_hook::libil2cpp::Return>::Actual) -> Self {
        actual
    }
}
