/** `lib.rs` içinde `pub(crate) const NAME: &str = "value"` (çok satır destekli). */
export function libRsConstValue(libText, constName, expectedValue) {
  const name = constName.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const val = expectedValue.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const re = new RegExp(`${name}:\\s*&str\\s*=\\s*"${val}"`, "s");
  return re.test(libText);
}