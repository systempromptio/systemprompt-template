//! `member_toolset!`: the `McpToolset` impl of a member toolset, its tool list
//! and its dispatch by tool name.

#[macro_export]
macro_rules! member_toolset {
    (
        $tools:ty,
        id: $id:expr,
        instructions: $instructions:expr,
        label: $label:literal,
        { $($name:literal => $handler:ident),+ $(,)? }
    ) => {
        #[$crate::__private::async_trait::async_trait]
        impl $crate::__private::McpToolset for $tools {
            fn id(&self) -> &str {
                $id
            }

            fn instructions(&self) -> &'static str {
                $instructions
            }

            fn tools(&self) -> Vec<$crate::__private::rmcp::model::Tool> {
                use $crate::__private::McpToolHandler as _;
                vec![$($handler { tools: self }.tool_definition(&self.server)),+]
            }

            async fn call(
                &self,
                call: $crate::__private::ToolsetCall<'_>,
            ) -> Result<$crate::__private::rmcp::model::CallToolResult, $crate::__private::rmcp::ErrorData> {
                match call.request.name.as_ref() {
                    $($name => {
                        $crate::__private::execute(
                            call.executor,
                            &$handler { tools: self },
                            call.request,
                            call.caller,
                            call.client,
                        )
                        .await
                    },)+
                    other => Err($crate::__private::rmcp::ErrorData::invalid_params(
                        format!("unknown {} tool {other}", $label),
                        None,
                    )),
                }
            }
        }
    };
}
