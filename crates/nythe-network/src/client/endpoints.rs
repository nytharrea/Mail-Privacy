use super::url_policy::{
    is_access_key_allowed_path, is_http_token, is_public_endpoint, json_headers, parse_json_or_text,
};
use super::{Call, NytheClient, NytheError, COOKIE_PREFIX, IMPORT_TIMEOUT, RAW_TIMEOUT};
use nythe_domain::models::{
    AliasFilter, AliasListResponse, AliasPinRequest, AliasRequest, CreateAliasResponse,
    DefaultsResponse,
};
use nythe_utils::random::random_hex;
use nythe_utils::{build_aliases_query_path, encode_path_segment};
use serde_json::Value;

impl NytheClient {
    pub fn execute_raw_json(
        &self,
        method: &str,
        path: &str,
        json_body: Option<&str>,
    ) -> Result<Value, NytheError> {
        if !is_http_token(method) {
            return Err(NytheError::InvalidBaseUrl(
                "Request method is invalid.".to_string(),
            ));
        }
        let raw_token = self.current_token().unwrap_or_default();
        let is_cookie = raw_token.starts_with(COOKIE_PREFIX);
        if !raw_token.is_empty() && !is_cookie && !is_access_key_allowed_path(path) {
            return Err(NytheError::WebSessionRequired(
                "This endpoint requires a full Email or Passkey session (not available with an Access Key)."
                    .to_string(),
            ));
        }
        let scoped_path = Self::resolve_scoped_path(path, is_cookie);

        let body = json_body.filter(|b| !b.is_empty());
        let mut headers = vec![(
            "Accept".to_string(),
            "application/json, text/plain, text/csv, */*".to_string(),
        )];
        if body.is_some() {
            headers.push(("Content-Type".to_string(), "application/json".to_string()));
        }
        if !raw_token.is_empty() && !is_public_endpoint(&scoped_path) {
            headers.extend(Self::auth_headers(&raw_token)?);
        }

        let response = Self::require_success(self.execute(&Call {
            method,
            path: &scoped_path,
            headers,
            body: body.map(|b| b.as_bytes().to_vec()),
            timeout: RAW_TIMEOUT,
            retry_on_html: false,
        })?)?;
        Ok(parse_json_or_text(&response.body))
    }

    pub fn import_aliases_csv(&self, csv_text: &str) -> Result<Value, NytheError> {
        if csv_text.trim().is_empty() {
            return Err(NytheError::SerializationError(
                "CSV content is empty.".to_string(),
            ));
        }

        let raw_token = self.current_token().unwrap_or_default();
        let is_cookie = raw_token.starts_with(COOKIE_PREFIX);
        if !raw_token.is_empty() && !is_cookie {
            return Err(NytheError::WebSessionRequired(
                "CSV import requires a full Email or Passkey session.".to_string(),
            ));
        }
        let path = Self::resolve_scoped_path("/v1/aliases/import", is_cookie);
        let boundary = format!("----NytheCsvImport{}", random_hex(12));
        let mut body = Vec::with_capacity(csv_text.len() + 256);
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"aliases.csv\"\r\nContent-Type: text/csv; charset=utf-8\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(csv_text.as_bytes());
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

        let mut headers = json_headers(false);
        headers.push((
            "Content-Type".to_string(),
            format!("multipart/form-data; boundary={boundary}"),
        ));
        if !raw_token.is_empty() {
            headers.extend(Self::auth_headers(&raw_token)?);
        }

        let response = Self::require_success(self.execute(&Call {
            method: "POST",
            path: &path,
            headers,
            body: Some(body),
            timeout: IMPORT_TIMEOUT,
            retry_on_html: false,
        })?)?;
        Ok(parse_json_or_text(&response.body))
    }

    pub fn fetch_aliases(&self, filter: &AliasFilter) -> Result<AliasListResponse, NytheError> {
        let path = build_aliases_query_path(filter);
        self.execute_authenticated("GET", &path, None, true)
    }

    pub fn fetch_defaults(&self) -> Result<DefaultsResponse, NytheError> {
        self.execute_authenticated("GET", "/v1/api/defaults", None, true)
    }

    pub fn create_alias(&self, req: &AliasRequest) -> Result<CreateAliasResponse, NytheError> {
        let body = serde_json::to_string(req)
            .map_err(|e| NytheError::SerializationError(e.to_string()))?;
        self.execute_authenticated("POST", "/v1/api/alias", Some(&body), true)
    }

    pub fn update_alias(&self, alias_id: &str, req: &AliasRequest) -> Result<Value, NytheError> {
        let body = serde_json::to_string(req)
            .map_err(|e| NytheError::SerializationError(e.to_string()))?;
        let path = format!("/v1/api/alias/{}", encode_path_segment(alias_id));
        self.execute_authenticated("PUT", &path, Some(&body), true)
    }

    pub fn pin_alias(&self, alias_id: &str, pinned: bool) -> Result<Value, NytheError> {
        let body = serde_json::to_string(&AliasPinRequest { pinned })
            .map_err(|e| NytheError::SerializationError(e.to_string()))?;
        let path = format!("/v1/api/alias/{}/pin", encode_path_segment(alias_id));
        self.execute_authenticated("PUT", &path, Some(&body), true)
    }

    pub fn delete_alias(&self, alias_id: &str) -> Result<Value, NytheError> {
        let path = format!("/v1/api/alias/{}", encode_path_segment(alias_id));
        self.execute_authenticated("DELETE", &path, None, true)
    }
}
