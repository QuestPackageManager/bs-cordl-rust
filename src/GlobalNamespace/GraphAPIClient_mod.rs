#[cfg(feature = "cordl_class_GraphAPIClient")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct GraphAPIClient {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub _graphUrl: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub _graphAccessToken: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub _client: quest_hook::libil2cpp::Gc<crate::System::Net::Http::HttpClient>,
    pub _configureRequestHeaders: quest_hook::libil2cpp::Gc<
        crate::System::Action_1<
            quest_hook::libil2cpp::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>,
        >,
    >,
}
#[cfg(feature = "cordl_class_GraphAPIClient")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::GraphAPIClient {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "GraphAPIClient";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "GraphAPIClient")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "", "GraphAPIClient"))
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
#[cfg(feature = "GraphAPIClient")]
impl std::ops::Deref for crate::GlobalNamespace::GraphAPIClient {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "GraphAPIClient")]
impl std::ops::DerefMut for crate::GlobalNamespace::GraphAPIClient {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "GraphAPIClient")]
impl crate::GlobalNamespace::GraphAPIClient {
    #[cfg(feature = "GraphAPIClient+PostOptions")]
    pub type PostOptions = crate::GlobalNamespace::GraphAPIClient_PostOptions;
    pub fn CalculateDelayMsBeforeRetry(
        numAttempts: i32,
        postOptions: crate::GlobalNamespace::GraphAPIClient_PostOptions,
    ) -> quest_hook::libil2cpp::Result<i32> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD
                .get_or_init(|| {
                    let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo = <Self as quest_hook::libil2cpp::Type>::class()
                        .find_static_method::<
                            (i32, crate::GlobalNamespace::GraphAPIClient_PostOptions),
                            (),
                            i32,
                            2usize,
                        >("CalculateDelayMsBeforeRetry")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                < Self as quest_hook::libil2cpp::Type > ::class(),
                                "CalculateDelayMsBeforeRetry", 2usize
                            )
                        });
                    __cordl_base_method
                })
        };
        let __cordl_ret: i32 =
            unsafe { cordl_method_info.invoke_unchecked((), (numAttempts, postOptions))? };
        Ok(__cordl_ret.into())
    }
    pub fn New(
        graphUrl: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        graphAccessToken: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        configureRequestHeaders: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<
                quest_hook::libil2cpp::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                        quest_hook::libil2cpp::Gc<
                            crate::System::Action_1<
                                quest_hook::libil2cpp::Gc<
                                    crate::System::Net::Http::Headers::HttpRequestHeaders,
                                >,
                            >,
                        >,
                    ), (), (), 3usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () = unsafe {
            __cordl_ctor.invoke_unchecked(
                &mut *__cordl_object,
                (graphUrl, graphAccessToken, configureRequestHeaders),
            )?
        };
        Ok(__cordl_object.into())
    }
    pub fn PostLoggedOut<TRequest, TResponse>(
        &mut self,
        path: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        request: TRequest,
        postOptions: crate::GlobalNamespace::GraphAPIClient_PostOptions,
        cancellationToken: crate::System::Threading::CancellationToken,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task_1<TResponse>>,
    >
    where
        TRequest: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TResponse: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (TRequest, TResponse))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            TRequest,
                            crate::GlobalNamespace::GraphAPIClient_PostOptions,
                            crate::System::Threading::CancellationToken,
                        ), (TRequest, TResponse), quest_hook::libil2cpp::Gc<
                            crate::System::Threading::Tasks::Task_1<TResponse>,
                        >, 4usize>("PostLoggedOut")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "PostLoggedOut",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(TRequest, TResponse)>()
                    .unwrap_or_else(|e| {
                        panic!(
                            "failed to instantiate generic method {}: {e:?}",
                            "PostLoggedOut"
                        )
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "PostLoggedOut"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<TResponse>,
        > = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (path, request, postOptions, cancellationToken))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Post_Il2CppString_TRequest_GraphAPIClient_PostOptions_CancellationToken0<
        TRequest,
        TResponse,
    >(
        &mut self,
        path: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        accessToken: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        request: TRequest,
        postOptions: crate::GlobalNamespace::GraphAPIClient_PostOptions,
        cancellationToken: crate::System::Threading::CancellationToken,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task_1<TResponse>>,
    >
    where
        TRequest: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
        TResponse: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (TRequest, TResponse))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            TRequest,
                            crate::GlobalNamespace::GraphAPIClient_PostOptions,
                            crate::System::Threading::CancellationToken,
                        ), (TRequest, TResponse), quest_hook::libil2cpp::Gc<
                            crate::System::Threading::Tasks::Task_1<TResponse>,
                        >, 5usize>("Post")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Post",
                                5usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(TRequest, TResponse)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Post")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Post"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<TResponse>,
        > = unsafe {
            cordl_method_info.invoke_unchecked(
                self,
                (path, accessToken, request, postOptions, cancellationToken),
            )?
        };
        Ok(__cordl_ret.into())
    }
    pub fn Post_Uri_HttpContent_CancellationToken1<TResponse>(
        &mut self,
        uri: quest_hook::libil2cpp::Gc<crate::System::Uri>,
        accessToken: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        httpContent: quest_hook::libil2cpp::Gc<crate::System::Net::Http::HttpContent>,
        cancellationToken: crate::System::Threading::CancellationToken,
    ) -> quest_hook::libil2cpp::Result<
        quest_hook::libil2cpp::Gc<crate::System::Threading::Tasks::Task_1<TResponse>>,
    >
    where
        TResponse: quest_hook::libil2cpp::Type
            + quest_hook::libil2cpp::Argument
            + quest_hook::libil2cpp::Returned,
    {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: quest_hook::libil2cpp::GenericCache<quest_hook::libil2cpp::MethodInfo> =
                quest_hook::libil2cpp::GenericCache::new();
            METHOD.get::<(Self, (TResponse))>(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<crate::System::Uri>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<crate::System::Net::Http::HttpContent>,
                            crate::System::Threading::CancellationToken,
                        ), (TResponse), quest_hook::libil2cpp::Gc<
                            crate::System::Threading::Tasks::Task_1<TResponse>,
                        >, 4usize>("Post")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                "Post",
                                4usize
                            )
                        });
                __cordl_base_method
                    .make_generic::<(TResponse)>()
                    .unwrap_or_else(|e| {
                        panic!("failed to instantiate generic method {}: {e:?}", "Post")
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "generic method instantiation returned no method for {}",
                            "Post"
                        )
                    })
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Gc<
            crate::System::Threading::Tasks::Task_1<TResponse>,
        > = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (uri, accessToken, httpContent, cancellationToken))?
        };
        Ok(__cordl_ret.into())
    }
    pub fn _ctor(
        &mut self,
        graphUrl: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        graphAccessToken: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        configureRequestHeaders: quest_hook::libil2cpp::Gc<
            crate::System::Action_1<
                quest_hook::libil2cpp::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>,
            >,
        >,
    ) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
                            quest_hook::libil2cpp::Gc<
                                crate::System::Action_1<
                                    quest_hook::libil2cpp::Gc<
                                        crate::System::Net::Http::Headers::HttpRequestHeaders,
                                    >,
                                >,
                            >,
                        ), (), quest_hook::libil2cpp::Void, 3usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                3usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void = unsafe {
            cordl_method_info
                .invoke_unchecked(self, (graphUrl, graphAccessToken, configureRequestHeaders))?
        };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_GraphAPIClient")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::GraphAPIClient {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GraphAPIClient")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::GlobalNamespace::GraphAPIClient {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_GraphAPIClient+PostOptions")]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
#[cfg_attr(feature = "derive_Clone", derive(Clone))]
#[cfg_attr(feature = "derive_Default", derive(Default))]
#[cfg_attr(feature = "derive_PartialEq", derive(PartialEq))]
#[repr(C)]
pub struct GraphAPIClient_PostOptions {
    pub MaxRetries: i32,
    pub MinWaitTimeForRetryMs: i32,
    pub WithExponentialBackoff: bool,
}
#[cfg(feature = "cordl_class_GraphAPIClient+PostOptions")]
unsafe impl quest_hook::libil2cpp::Type for crate::GlobalNamespace::GraphAPIClient_PostOptions {
    type Held<'a> = Self;
    type HeldRaw = Self;
    const NAMESPACE: &'static str = "";
    const CLASS_NAME: &'static str = "GraphAPIClient/PostOptions";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("", "GraphAPIClient/PostOptions")
                .unwrap_or_else(|| {
                    panic!("Class {}.{} not found", "", "GraphAPIClient/PostOptions")
                })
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
#[cfg(feature = "cordl_class_GraphAPIClient+PostOptions")]
unsafe impl quest_hook::libil2cpp::Argument for crate::GlobalNamespace::GraphAPIClient_PostOptions {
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
#[cfg(feature = "cordl_class_GraphAPIClient+PostOptions")]
unsafe impl quest_hook::libil2cpp::Parameter
    for crate::GlobalNamespace::GraphAPIClient_PostOptions
{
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
#[cfg(feature = "cordl_class_GraphAPIClient+PostOptions")]
unsafe impl quest_hook::libil2cpp::Returned for crate::GlobalNamespace::GraphAPIClient_PostOptions {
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
#[cfg(feature = "cordl_class_GraphAPIClient+PostOptions")]
unsafe impl quest_hook::libil2cpp::Return for crate::GlobalNamespace::GraphAPIClient_PostOptions {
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
#[cfg(feature = "cordl_class_GraphAPIClient+PostOptions")]
unsafe impl quest_hook::libil2cpp::ThisArgument
    for crate::GlobalNamespace::GraphAPIClient_PostOptions
{
    type Type = Self;
    fn matches_method(method: &quest_hook::libil2cpp::MethodInfo) -> bool {
        <Self as quest_hook::libil2cpp::Type>::matches_this_argument(method)
    }
    fn invokable(&mut self) -> *mut std::ffi::c_void {
        <&mut Self as quest_hook::libil2cpp::ThisArgument>::invokable(&mut &mut *self)
    }
}
#[cfg(feature = "GraphAPIClient+PostOptions")]
impl crate::GlobalNamespace::GraphAPIClient_PostOptions {}
