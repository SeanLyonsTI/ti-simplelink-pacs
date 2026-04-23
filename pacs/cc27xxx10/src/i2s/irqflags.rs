#[doc = "Register `IRQFLAGS` reader"]
pub type R = crate::R<IrqflagsSpec>;
#[doc = "This interrupt set when INPTRNXT or OUTPTRNXT has not been loaded with the next block address in time. This error requires a complete restart since word synchronization has been lost. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.PTRERR).\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ptrerr {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Ptrerr> for bool {
    #[inline(always)]
    fn from(variant: Ptrerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PTRERR` reader - This interrupt set when INPTRNXT or OUTPTRNXT has not been loaded with the next block address in time. This error requires a complete restart since word synchronization has been lost. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.PTRERR)."]
pub type PtrerrR = crate::BitReader<Ptrerr>;
impl PtrerrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ptrerr {
        match self.bits {
            true => Ptrerr::Set,
            false => Ptrerr::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Ptrerr::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Ptrerr::Clr
    }
}
#[doc = "This interrupt is set when: - An unexpected WCLK edge occurs during the data delay period of a phase. Note unexpected WCLK edges during the word and idle periods of the phase are not detected. - In dual-phase mode, when two WCLK edges are less than 4 BCLK cycles apart. - In single-phase mode, when a WCLK pulse occurs before the last channel. This error requires a complete restart since word synchronization has been lost. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.WCLKERR).\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wclkerr {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Wclkerr> for bool {
    #[inline(always)]
    fn from(variant: Wclkerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WCLKERR` reader - This interrupt is set when: - An unexpected WCLK edge occurs during the data delay period of a phase. Note unexpected WCLK edges during the word and idle periods of the phase are not detected. - In dual-phase mode, when two WCLK edges are less than 4 BCLK cycles apart. - In single-phase mode, when a WCLK pulse occurs before the last channel. This error requires a complete restart since word synchronization has been lost. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.WCLKERR)."]
pub type WclkerrR = crate::BitReader<Wclkerr>;
impl WclkerrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wclkerr {
        match self.bits {
            true => Wclkerr::Set,
            false => Wclkerr::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Wclkerr::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Wclkerr::Clr
    }
}
#[doc = "This interrupt set when a DMA operation is not completed in time (that is audio output buffer underflow, or audio input buffer overflow). This error requires a complete restart since word synchronization has been lost. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.BUSERR). Note that DMA initiated transactions to illegal addresses will not trigger an interrupt. The response to such transactions is undefined.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buserr {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Buserr> for bool {
    #[inline(always)]
    fn from(variant: Buserr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSERR` reader - This interrupt set when a DMA operation is not completed in time (that is audio output buffer underflow, or audio input buffer overflow). This error requires a complete restart since word synchronization has been lost. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.BUSERR). Note that DMA initiated transactions to illegal addresses will not trigger an interrupt. The response to such transactions is undefined."]
pub type BuserrR = crate::BitReader<Buserr>;
impl BuserrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Buserr {
        match self.bits {
            true => Buserr::Set,
            false => Buserr::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Buserr::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Buserr::Clr
    }
}
#[doc = "Set when the sample stamp generator does not detect a positive WCLK edge for 65535 clk periods. This signalizes that the internal or external BCLK and WCLK generator source has been disabled. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.WCLKTIMEOUT).\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wclktimeout {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Wclktimeout> for bool {
    #[inline(always)]
    fn from(variant: Wclktimeout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WCLKTIMEOUT` reader - Set when the sample stamp generator does not detect a positive WCLK edge for 65535 clk periods. This signalizes that the internal or external BCLK and WCLK generator source has been disabled. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.WCLKTIMEOUT)."]
pub type WclktimeoutR = crate::BitReader<Wclktimeout>;
impl WclktimeoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wclktimeout {
        match self.bits {
            true => Wclktimeout::Set,
            false => Wclktimeout::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Wclktimeout::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Wclktimeout::Clr
    }
}
#[doc = "This interrupt is set when condition for this bit field event occurs (auto cleared when output pointer is updated - OUTPTRNXT), see description of OUTPTRNXT register for details\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmaout {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Dmaout> for bool {
    #[inline(always)]
    fn from(variant: Dmaout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAOUT` reader - This interrupt is set when condition for this bit field event occurs (auto cleared when output pointer is updated - OUTPTRNXT), see description of OUTPTRNXT register for details"]
pub type DmaoutR = crate::BitReader<Dmaout>;
impl DmaoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dmaout {
        match self.bits {
            true => Dmaout::Set,
            false => Dmaout::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Dmaout::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Dmaout::Clr
    }
}
#[doc = "This interrupt is set when condition for this bit field event occurs (auto cleared when input pointer is updated - AIFINPTRNEXT), see description of AIFINPTRNEXT register for details.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmain {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Dmain> for bool {
    #[inline(always)]
    fn from(variant: Dmain) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAIN` reader - This interrupt is set when condition for this bit field event occurs (auto cleared when input pointer is updated - AIFINPTRNEXT), see description of AIFINPTRNEXT register for details."]
pub type DmainR = crate::BitReader<Dmain>;
impl DmainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dmain {
        match self.bits {
            true => Dmain::Set,
            false => Dmain::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Dmain::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Dmain::Clr
    }
}
#[doc = "This interrupt is set when xcnt counter is captured either by events or software. Needs to be cleared by software.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Xcntcapt {
    #[doc = "1: Interrupt occured"]
    Set = 1,
    #[doc = "0: Interrupt did not occur"]
    Clr = 0,
}
impl From<Xcntcapt> for bool {
    #[inline(always)]
    fn from(variant: Xcntcapt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `XCNTCAPT` reader - This interrupt is set when xcnt counter is captured either by events or software. Needs to be cleared by software."]
pub type XcntcaptR = crate::BitReader<Xcntcapt>;
impl XcntcaptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Xcntcapt {
        match self.bits {
            true => Xcntcapt::Set,
            false => Xcntcapt::Clr,
        }
    }
    #[doc = "Interrupt occured"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Xcntcapt::Set
    }
    #[doc = "Interrupt did not occur"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Xcntcapt::Clr
    }
}
impl R {
    #[doc = "Bit 0 - This interrupt set when INPTRNXT or OUTPTRNXT has not been loaded with the next block address in time. This error requires a complete restart since word synchronization has been lost. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.PTRERR)."]
    #[inline(always)]
    pub fn ptrerr(&self) -> PtrerrR {
        PtrerrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This interrupt is set when: - An unexpected WCLK edge occurs during the data delay period of a phase. Note unexpected WCLK edges during the word and idle periods of the phase are not detected. - In dual-phase mode, when two WCLK edges are less than 4 BCLK cycles apart. - In single-phase mode, when a WCLK pulse occurs before the last channel. This error requires a complete restart since word synchronization has been lost. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.WCLKERR)."]
    #[inline(always)]
    pub fn wclkerr(&self) -> WclkerrR {
        WclkerrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This interrupt set when a DMA operation is not completed in time (that is audio output buffer underflow, or audio input buffer overflow). This error requires a complete restart since word synchronization has been lost. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.BUSERR). Note that DMA initiated transactions to illegal addresses will not trigger an interrupt. The response to such transactions is undefined."]
    #[inline(always)]
    pub fn buserr(&self) -> BuserrR {
        BuserrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set when the sample stamp generator does not detect a positive WCLK edge for 65535 clk periods. This signalizes that the internal or external BCLK and WCLK generator source has been disabled. The bit is sticky and may only be cleared by software (by writing '1' to IRQCLR.WCLKTIMEOUT)."]
    #[inline(always)]
    pub fn wclktimeout(&self) -> WclktimeoutR {
        WclktimeoutR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - This interrupt is set when condition for this bit field event occurs (auto cleared when output pointer is updated - OUTPTRNXT), see description of OUTPTRNXT register for details"]
    #[inline(always)]
    pub fn dmaout(&self) -> DmaoutR {
        DmaoutR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - This interrupt is set when condition for this bit field event occurs (auto cleared when input pointer is updated - AIFINPTRNEXT), see description of AIFINPTRNEXT register for details."]
    #[inline(always)]
    pub fn dmain(&self) -> DmainR {
        DmainR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - This interrupt is set when xcnt counter is captured either by events or software. Needs to be cleared by software."]
    #[inline(always)]
    pub fn xcntcapt(&self) -> XcntcaptR {
        XcntcaptR::new(((self.bits >> 6) & 1) != 0)
    }
}
#[doc = "This registers gives the raw interrupt status\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`irqflags::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrqflagsSpec;
impl crate::RegisterSpec for IrqflagsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irqflags::R`](R) reader structure"]
impl crate::Readable for IrqflagsSpec {}
#[doc = "`reset()` method sets IRQFLAGS to value 0"]
impl crate::Resettable for IrqflagsSpec {
    const RESET_VALUE: u32 = 0;
}
