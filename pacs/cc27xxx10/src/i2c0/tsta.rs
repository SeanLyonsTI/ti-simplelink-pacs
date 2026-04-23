#[doc = "Register `TSTA` reader"]
pub type R = crate::R<TstaSpec>;
#[doc = "This field reflects the receive request status.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rreq {
    #[doc = "1: The target has outstanding receive data from the external controller and is using clock stretching to delay the controller until data has been read from the TDR register"]
    Set = 1,
    #[doc = "0: No outstanding receive data"]
    Clr = 0,
}
impl From<Rreq> for bool {
    #[inline(always)]
    fn from(variant: Rreq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RREQ` reader - This field reflects the receive request status."]
pub type RreqR = crate::BitReader<Rreq>;
impl RreqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rreq {
        match self.bits {
            true => Rreq::Set,
            false => Rreq::Clr,
        }
    }
    #[doc = "The target has outstanding receive data from the external controller and is using clock stretching to delay the controller until data has been read from the TDR register"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Rreq::Set
    }
    #[doc = "No outstanding receive data"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Rreq::Clr
    }
}
#[doc = "This field reflects the transmit request status\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Treq {
    #[doc = "1: The I2C has been addressed as a target transmitter and is using clock stretching to delay the controller until data has been written to the TDR register"]
    Set = 1,
    #[doc = "0: No outstanding transmit request"]
    Clr = 0,
}
impl From<Treq> for bool {
    #[inline(always)]
    fn from(variant: Treq) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TREQ` reader - This field reflects the transmit request status"]
pub type TreqR = crate::BitReader<Treq>;
impl TreqR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Treq {
        match self.bits {
            true => Treq::Set,
            false => Treq::Clr,
        }
    }
    #[doc = "The I2C has been addressed as a target transmitter and is using clock stretching to delay the controller until data has been written to the TDR register"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Treq::Set
    }
    #[doc = "No outstanding transmit request"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Treq::Clr
    }
}
#[doc = "First byte received. This bit is only applicable when the TSTA.RREQ bit is set and is automatically cleared when data has been read from the TDR register. Note: This bit is not used for target transmit operations.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fbr {
    #[doc = "1: The first byte following the target's own address has been received."]
    Set = 1,
    #[doc = "0: The first byte following the target's own address has not been received"]
    Clr = 0,
}
impl From<Fbr> for bool {
    #[inline(always)]
    fn from(variant: Fbr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FBR` reader - First byte received. This bit is only applicable when the TSTA.RREQ bit is set and is automatically cleared when data has been read from the TDR register. Note: This bit is not used for target transmit operations."]
pub type FbrR = crate::BitReader<Fbr>;
impl FbrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Fbr {
        match self.bits {
            true => Fbr::Set,
            false => Fbr::Clr,
        }
    }
    #[doc = "The first byte following the target's own address has been received."]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Fbr::Set
    }
    #[doc = "The first byte following the target's own address has not been received"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Fbr::Clr
    }
}
impl R {
    #[doc = "Bit 0 - This field reflects the receive request status."]
    #[inline(always)]
    pub fn rreq(&self) -> RreqR {
        RreqR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This field reflects the transmit request status"]
    #[inline(always)]
    pub fn treq(&self) -> TreqR {
        TreqR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - First byte received. This bit is only applicable when the TSTA.RREQ bit is set and is automatically cleared when data has been read from the TDR register. Note: This bit is not used for target transmit operations."]
    #[inline(always)]
    pub fn fbr(&self) -> FbrR {
        FbrR::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "Target status This register functions as a status register of the target.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`tsta::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TstaSpec;
impl crate::RegisterSpec for TstaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`tsta::R`](R) reader structure"]
impl crate::Readable for TstaSpec {}
#[doc = "`reset()` method sets TSTA to value 0"]
impl crate::Resettable for TstaSpec {
    const RESET_VALUE: u32 = 0;
}
