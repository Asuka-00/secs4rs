//! GEM Stream-3 物料 GRANT 辅助。
//! GEM Stream-3 materials GRANT helpers.

use crate::hsms::HsmsMessage;
use crate::hsms_ss::HsmsSsCommunicator;
use crate::SecsMessage;

use super::ack::Grant;
use super::error::GemError;

/// S3F16 物料多块 GRANT。 / S3F16 Materials Multi-block Grant.
pub fn s3f16(
    comm: &HsmsSsCommunicator,
    primary: &HsmsMessage,
    grant: Grant,
) -> Result<bool, GemError> {
    if !primary.wbit() {
        return Ok(false);
    }
    comm.send_data_reply(primary, 3, 16, false, grant.secs2())?;
    Ok(true)
}
