#[doc = "Register `DMA` reader"]
pub type R = crate::R<DmaSpec>;
#[doc = "Register `DMA` writer"]
pub type W = crate::W<DmaSpec>;
#[doc = "Channel A Trigger Select the condition that triggers DMA channel A request. Non-enumerated values are not supported and ignored.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trgcha {
    #[doc = "4: Reads of TXT3 or TXTXBUF3 trigger request"]
    Rdtxt3 = 4,
    #[doc = "3: Writes to TXT3 or TXTX3 trigger request"]
    Wrtxt3 = 3,
    #[doc = "2: Completion of AES operation triggers request"]
    Aesdone = 2,
    #[doc = "1: Start of AES operation triggers request"]
    Aesstart = 1,
    #[doc = "0: DMA requests are disabled"]
    Dis = 0,
}
impl From<Trgcha> for u8 {
    #[inline(always)]
    fn from(variant: Trgcha) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trgcha {
    type Ux = u8;
}
impl crate::IsEnum for Trgcha {}
#[doc = "Field `TRGCHA` reader - Channel A Trigger Select the condition that triggers DMA channel A request. Non-enumerated values are not supported and ignored."]
pub type TrgchaR = crate::FieldReader<Trgcha>;
impl TrgchaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trgcha> {
        match self.bits {
            4 => Some(Trgcha::Rdtxt3),
            3 => Some(Trgcha::Wrtxt3),
            2 => Some(Trgcha::Aesdone),
            1 => Some(Trgcha::Aesstart),
            0 => Some(Trgcha::Dis),
            _ => None,
        }
    }
    #[doc = "Reads of TXT3 or TXTXBUF3 trigger request"]
    #[inline(always)]
    pub fn is_rdtxt3(&self) -> bool {
        *self == Trgcha::Rdtxt3
    }
    #[doc = "Writes to TXT3 or TXTX3 trigger request"]
    #[inline(always)]
    pub fn is_wrtxt3(&self) -> bool {
        *self == Trgcha::Wrtxt3
    }
    #[doc = "Completion of AES operation triggers request"]
    #[inline(always)]
    pub fn is_aesdone(&self) -> bool {
        *self == Trgcha::Aesdone
    }
    #[doc = "Start of AES operation triggers request"]
    #[inline(always)]
    pub fn is_aesstart(&self) -> bool {
        *self == Trgcha::Aesstart
    }
    #[doc = "DMA requests are disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Trgcha::Dis
    }
}
#[doc = "Field `TRGCHA` writer - Channel A Trigger Select the condition that triggers DMA channel A request. Non-enumerated values are not supported and ignored."]
pub type TrgchaW<'a, REG> = crate::FieldWriter<'a, REG, 3, Trgcha>;
impl<'a, REG> TrgchaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Reads of TXT3 or TXTXBUF3 trigger request"]
    #[inline(always)]
    pub fn rdtxt3(self) -> &'a mut crate::W<REG> {
        self.variant(Trgcha::Rdtxt3)
    }
    #[doc = "Writes to TXT3 or TXTX3 trigger request"]
    #[inline(always)]
    pub fn wrtxt3(self) -> &'a mut crate::W<REG> {
        self.variant(Trgcha::Wrtxt3)
    }
    #[doc = "Completion of AES operation triggers request"]
    #[inline(always)]
    pub fn aesdone(self) -> &'a mut crate::W<REG> {
        self.variant(Trgcha::Aesdone)
    }
    #[doc = "Start of AES operation triggers request"]
    #[inline(always)]
    pub fn aesstart(self) -> &'a mut crate::W<REG> {
        self.variant(Trgcha::Aesstart)
    }
    #[doc = "DMA requests are disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Trgcha::Dis)
    }
}
#[doc = "Channel A Read Write Address The DMA accesses DMACHA to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Adrcha {
    #[doc = "3: Start address is TXTXBUF0"]
    Txtxbuf0 = 3,
    #[doc = "2: Start address is BUF0"]
    Buf0 = 2,
    #[doc = "1: Start address is TXTX0"]
    Txtx0 = 1,
    #[doc = "0: Start address is TXT0"]
    Txt0 = 0,
}
impl From<Adrcha> for u8 {
    #[inline(always)]
    fn from(variant: Adrcha) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Adrcha {
    type Ux = u8;
}
impl crate::IsEnum for Adrcha {}
#[doc = "Field `ADRCHA` reader - Channel A Read Write Address The DMA accesses DMACHA to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration."]
pub type AdrchaR = crate::FieldReader<Adrcha>;
impl AdrchaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adrcha {
        match self.bits {
            3 => Adrcha::Txtxbuf0,
            2 => Adrcha::Buf0,
            1 => Adrcha::Txtx0,
            0 => Adrcha::Txt0,
            _ => unreachable!(),
        }
    }
    #[doc = "Start address is TXTXBUF0"]
    #[inline(always)]
    pub fn is_txtxbuf0(&self) -> bool {
        *self == Adrcha::Txtxbuf0
    }
    #[doc = "Start address is BUF0"]
    #[inline(always)]
    pub fn is_buf0(&self) -> bool {
        *self == Adrcha::Buf0
    }
    #[doc = "Start address is TXTX0"]
    #[inline(always)]
    pub fn is_txtx0(&self) -> bool {
        *self == Adrcha::Txtx0
    }
    #[doc = "Start address is TXT0"]
    #[inline(always)]
    pub fn is_txt0(&self) -> bool {
        *self == Adrcha::Txt0
    }
}
#[doc = "Field `ADRCHA` writer - Channel A Read Write Address The DMA accesses DMACHA to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration."]
pub type AdrchaW<'a, REG> = crate::FieldWriter<'a, REG, 2, Adrcha, crate::Safe>;
impl<'a, REG> AdrchaW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Start address is TXTXBUF0"]
    #[inline(always)]
    pub fn txtxbuf0(self) -> &'a mut crate::W<REG> {
        self.variant(Adrcha::Txtxbuf0)
    }
    #[doc = "Start address is BUF0"]
    #[inline(always)]
    pub fn buf0(self) -> &'a mut crate::W<REG> {
        self.variant(Adrcha::Buf0)
    }
    #[doc = "Start address is TXTX0"]
    #[inline(always)]
    pub fn txtx0(self) -> &'a mut crate::W<REG> {
        self.variant(Adrcha::Txtx0)
    }
    #[doc = "Start address is TXT0"]
    #[inline(always)]
    pub fn txt0(self) -> &'a mut crate::W<REG> {
        self.variant(Adrcha::Txt0)
    }
}
#[doc = "Channel B Trigger Select the condition that triggers DMA channel B request. Non-enumerated values are not supported and ignored.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trgchb {
    #[doc = "4: Reads of TXT3, or TXTXBUF3 trigger request"]
    Rdtxt3 = 4,
    #[doc = "3: Writes to TXT3, TXTX3, or TXTXBUF3 trigger request"]
    Wrtxt3 = 3,
    #[doc = "2: Completion of AES operation triggers request"]
    Aesdone = 2,
    #[doc = "1: Start of AES operation triggers request"]
    Aesstart = 1,
    #[doc = "0: DMA requests are disabled"]
    Dis = 0,
}
impl From<Trgchb> for u8 {
    #[inline(always)]
    fn from(variant: Trgchb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trgchb {
    type Ux = u8;
}
impl crate::IsEnum for Trgchb {}
#[doc = "Field `TRGCHB` reader - Channel B Trigger Select the condition that triggers DMA channel B request. Non-enumerated values are not supported and ignored."]
pub type TrgchbR = crate::FieldReader<Trgchb>;
impl TrgchbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trgchb> {
        match self.bits {
            4 => Some(Trgchb::Rdtxt3),
            3 => Some(Trgchb::Wrtxt3),
            2 => Some(Trgchb::Aesdone),
            1 => Some(Trgchb::Aesstart),
            0 => Some(Trgchb::Dis),
            _ => None,
        }
    }
    #[doc = "Reads of TXT3, or TXTXBUF3 trigger request"]
    #[inline(always)]
    pub fn is_rdtxt3(&self) -> bool {
        *self == Trgchb::Rdtxt3
    }
    #[doc = "Writes to TXT3, TXTX3, or TXTXBUF3 trigger request"]
    #[inline(always)]
    pub fn is_wrtxt3(&self) -> bool {
        *self == Trgchb::Wrtxt3
    }
    #[doc = "Completion of AES operation triggers request"]
    #[inline(always)]
    pub fn is_aesdone(&self) -> bool {
        *self == Trgchb::Aesdone
    }
    #[doc = "Start of AES operation triggers request"]
    #[inline(always)]
    pub fn is_aesstart(&self) -> bool {
        *self == Trgchb::Aesstart
    }
    #[doc = "DMA requests are disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Trgchb::Dis
    }
}
#[doc = "Field `TRGCHB` writer - Channel B Trigger Select the condition that triggers DMA channel B request. Non-enumerated values are not supported and ignored."]
pub type TrgchbW<'a, REG> = crate::FieldWriter<'a, REG, 3, Trgchb>;
impl<'a, REG> TrgchbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Reads of TXT3, or TXTXBUF3 trigger request"]
    #[inline(always)]
    pub fn rdtxt3(self) -> &'a mut crate::W<REG> {
        self.variant(Trgchb::Rdtxt3)
    }
    #[doc = "Writes to TXT3, TXTX3, or TXTXBUF3 trigger request"]
    #[inline(always)]
    pub fn wrtxt3(self) -> &'a mut crate::W<REG> {
        self.variant(Trgchb::Wrtxt3)
    }
    #[doc = "Completion of AES operation triggers request"]
    #[inline(always)]
    pub fn aesdone(self) -> &'a mut crate::W<REG> {
        self.variant(Trgchb::Aesdone)
    }
    #[doc = "Start of AES operation triggers request"]
    #[inline(always)]
    pub fn aesstart(self) -> &'a mut crate::W<REG> {
        self.variant(Trgchb::Aesstart)
    }
    #[doc = "DMA requests are disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Trgchb::Dis)
    }
}
#[doc = "Channel B Read Write Address The DMA accesses DMACHB to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Adrchb {
    #[doc = "3: Start address is TXTXBUF0"]
    Txtxbuf0 = 3,
    #[doc = "2: Start address is BUF0"]
    Buf0 = 2,
    #[doc = "1: Start address is TXTX0"]
    Txtx0 = 1,
    #[doc = "0: Start address is TXT0"]
    Txt0 = 0,
}
impl From<Adrchb> for u8 {
    #[inline(always)]
    fn from(variant: Adrchb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Adrchb {
    type Ux = u8;
}
impl crate::IsEnum for Adrchb {}
#[doc = "Field `ADRCHB` reader - Channel B Read Write Address The DMA accesses DMACHB to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration."]
pub type AdrchbR = crate::FieldReader<Adrchb>;
impl AdrchbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Adrchb {
        match self.bits {
            3 => Adrchb::Txtxbuf0,
            2 => Adrchb::Buf0,
            1 => Adrchb::Txtx0,
            0 => Adrchb::Txt0,
            _ => unreachable!(),
        }
    }
    #[doc = "Start address is TXTXBUF0"]
    #[inline(always)]
    pub fn is_txtxbuf0(&self) -> bool {
        *self == Adrchb::Txtxbuf0
    }
    #[doc = "Start address is BUF0"]
    #[inline(always)]
    pub fn is_buf0(&self) -> bool {
        *self == Adrchb::Buf0
    }
    #[doc = "Start address is TXTX0"]
    #[inline(always)]
    pub fn is_txtx0(&self) -> bool {
        *self == Adrchb::Txtx0
    }
    #[doc = "Start address is TXT0"]
    #[inline(always)]
    pub fn is_txt0(&self) -> bool {
        *self == Adrchb::Txt0
    }
}
#[doc = "Field `ADRCHB` writer - Channel B Read Write Address The DMA accesses DMACHB to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration."]
pub type AdrchbW<'a, REG> = crate::FieldWriter<'a, REG, 2, Adrchb, crate::Safe>;
impl<'a, REG> AdrchbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Start address is TXTXBUF0"]
    #[inline(always)]
    pub fn txtxbuf0(self) -> &'a mut crate::W<REG> {
        self.variant(Adrchb::Txtxbuf0)
    }
    #[doc = "Start address is BUF0"]
    #[inline(always)]
    pub fn buf0(self) -> &'a mut crate::W<REG> {
        self.variant(Adrchb::Buf0)
    }
    #[doc = "Start address is TXTX0"]
    #[inline(always)]
    pub fn txtx0(self) -> &'a mut crate::W<REG> {
        self.variant(Adrchb::Txtx0)
    }
    #[doc = "Start address is TXT0"]
    #[inline(always)]
    pub fn txt0(self) -> &'a mut crate::W<REG> {
        self.variant(Adrchb::Txt0)
    }
}
#[doc = "Done Action This field determines the side effects of DMA done. It is allowed to configure this field with an OR-combination of supported enums, with the exception that GATE_TRGAES_ON_CHA and GATE_TRGAES_ON_CHA_DEL must be mutually exclusive\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Doneact {
    #[doc = "8: DMA channel B done event clears TXT0 thru TXT3 if STA.STATE = IDLE. Event is ignored if condition is not met."]
    ClrTxtOnChb = 8,
    #[doc = "4: DMA channel A done event clears TXT0 thru TXT3 if STA.STATE = IDLE. Event is ignored if condition is not met."]
    ClrTxtOnCha = 4,
    #[doc = "2: Delayed gating of triggers defined in AUTOCFG.TRGAES Due to the pipelining of BUF writes, in certain modes, DMA CHA Done appears before the last but one AES operation has completed. Setting this bit, will gate the triggers defined in AUTOCFG.TRGAES only after the last write by CHA is consumed by AES FSM. Used in ECB,CBC,CBC-MAC modes (having multiple blocks encryption/decryption) to avoid spurious AES operation triggered on last read by CHB. For single mode operation, DMA.GATE_TRGAES_ON_CHA must be used."]
    GateTrgaesOnChaDel = 2,
    #[doc = "1: Triggers defined in AUTOCFG.TRGAES are gated when RIS.CHADONE = SET"]
    GateTrgaesOnCha = 1,
    #[doc = "0: DMA done has no side effect"]
    Dis = 0,
}
impl From<Doneact> for u8 {
    #[inline(always)]
    fn from(variant: Doneact) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Doneact {
    type Ux = u8;
}
impl crate::IsEnum for Doneact {}
#[doc = "Field `DONEACT` reader - Done Action This field determines the side effects of DMA done. It is allowed to configure this field with an OR-combination of supported enums, with the exception that GATE_TRGAES_ON_CHA and GATE_TRGAES_ON_CHA_DEL must be mutually exclusive"]
pub type DoneactR = crate::FieldReader<Doneact>;
impl DoneactR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Doneact> {
        match self.bits {
            8 => Some(Doneact::ClrTxtOnChb),
            4 => Some(Doneact::ClrTxtOnCha),
            2 => Some(Doneact::GateTrgaesOnChaDel),
            1 => Some(Doneact::GateTrgaesOnCha),
            0 => Some(Doneact::Dis),
            _ => None,
        }
    }
    #[doc = "DMA channel B done event clears TXT0 thru TXT3 if STA.STATE = IDLE. Event is ignored if condition is not met."]
    #[inline(always)]
    pub fn is_clr_txt_on_chb(&self) -> bool {
        *self == Doneact::ClrTxtOnChb
    }
    #[doc = "DMA channel A done event clears TXT0 thru TXT3 if STA.STATE = IDLE. Event is ignored if condition is not met."]
    #[inline(always)]
    pub fn is_clr_txt_on_cha(&self) -> bool {
        *self == Doneact::ClrTxtOnCha
    }
    #[doc = "Delayed gating of triggers defined in AUTOCFG.TRGAES Due to the pipelining of BUF writes, in certain modes, DMA CHA Done appears before the last but one AES operation has completed. Setting this bit, will gate the triggers defined in AUTOCFG.TRGAES only after the last write by CHA is consumed by AES FSM. Used in ECB,CBC,CBC-MAC modes (having multiple blocks encryption/decryption) to avoid spurious AES operation triggered on last read by CHB. For single mode operation, DMA.GATE_TRGAES_ON_CHA must be used."]
    #[inline(always)]
    pub fn is_gate_trgaes_on_cha_del(&self) -> bool {
        *self == Doneact::GateTrgaesOnChaDel
    }
    #[doc = "Triggers defined in AUTOCFG.TRGAES are gated when RIS.CHADONE = SET"]
    #[inline(always)]
    pub fn is_gate_trgaes_on_cha(&self) -> bool {
        *self == Doneact::GateTrgaesOnCha
    }
    #[doc = "DMA done has no side effect"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Doneact::Dis
    }
}
#[doc = "Field `DONEACT` writer - Done Action This field determines the side effects of DMA done. It is allowed to configure this field with an OR-combination of supported enums, with the exception that GATE_TRGAES_ON_CHA and GATE_TRGAES_ON_CHA_DEL must be mutually exclusive"]
pub type DoneactW<'a, REG> = crate::FieldWriter<'a, REG, 4, Doneact>;
impl<'a, REG> DoneactW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "DMA channel B done event clears TXT0 thru TXT3 if STA.STATE = IDLE. Event is ignored if condition is not met."]
    #[inline(always)]
    pub fn clr_txt_on_chb(self) -> &'a mut crate::W<REG> {
        self.variant(Doneact::ClrTxtOnChb)
    }
    #[doc = "DMA channel A done event clears TXT0 thru TXT3 if STA.STATE = IDLE. Event is ignored if condition is not met."]
    #[inline(always)]
    pub fn clr_txt_on_cha(self) -> &'a mut crate::W<REG> {
        self.variant(Doneact::ClrTxtOnCha)
    }
    #[doc = "Delayed gating of triggers defined in AUTOCFG.TRGAES Due to the pipelining of BUF writes, in certain modes, DMA CHA Done appears before the last but one AES operation has completed. Setting this bit, will gate the triggers defined in AUTOCFG.TRGAES only after the last write by CHA is consumed by AES FSM. Used in ECB,CBC,CBC-MAC modes (having multiple blocks encryption/decryption) to avoid spurious AES operation triggered on last read by CHB. For single mode operation, DMA.GATE_TRGAES_ON_CHA must be used."]
    #[inline(always)]
    pub fn gate_trgaes_on_cha_del(self) -> &'a mut crate::W<REG> {
        self.variant(Doneact::GateTrgaesOnChaDel)
    }
    #[doc = "Triggers defined in AUTOCFG.TRGAES are gated when RIS.CHADONE = SET"]
    #[inline(always)]
    pub fn gate_trgaes_on_cha(self) -> &'a mut crate::W<REG> {
        self.variant(Doneact::GateTrgaesOnCha)
    }
    #[doc = "DMA done has no side effect"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Doneact::Dis)
    }
}
impl R {
    #[doc = "Bits 0:2 - Channel A Trigger Select the condition that triggers DMA channel A request. Non-enumerated values are not supported and ignored."]
    #[inline(always)]
    pub fn trgcha(&self) -> TrgchaR {
        TrgchaR::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:5 - Channel A Read Write Address The DMA accesses DMACHA to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration."]
    #[inline(always)]
    pub fn adrcha(&self) -> AdrchaR {
        AdrchaR::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 8:10 - Channel B Trigger Select the condition that triggers DMA channel B request. Non-enumerated values are not supported and ignored."]
    #[inline(always)]
    pub fn trgchb(&self) -> TrgchbR {
        TrgchbR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 12:13 - Channel B Read Write Address The DMA accesses DMACHB to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration."]
    #[inline(always)]
    pub fn adrchb(&self) -> AdrchbR {
        AdrchbR::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 16:19 - Done Action This field determines the side effects of DMA done. It is allowed to configure this field with an OR-combination of supported enums, with the exception that GATE_TRGAES_ON_CHA and GATE_TRGAES_ON_CHA_DEL must be mutually exclusive"]
    #[inline(always)]
    pub fn doneact(&self) -> DoneactR {
        DoneactR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Channel A Trigger Select the condition that triggers DMA channel A request. Non-enumerated values are not supported and ignored."]
    #[inline(always)]
    #[must_use]
    pub fn trgcha(&mut self) -> TrgchaW<DmaSpec> {
        TrgchaW::new(self, 0)
    }
    #[doc = "Bits 4:5 - Channel A Read Write Address The DMA accesses DMACHA to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration."]
    #[inline(always)]
    #[must_use]
    pub fn adrcha(&mut self) -> AdrchaW<DmaSpec> {
        AdrchaW::new(self, 4)
    }
    #[doc = "Bits 8:10 - Channel B Trigger Select the condition that triggers DMA channel B request. Non-enumerated values are not supported and ignored."]
    #[inline(always)]
    #[must_use]
    pub fn trgchb(&mut self) -> TrgchbW<DmaSpec> {
        TrgchbW::new(self, 8)
    }
    #[doc = "Bits 12:13 - Channel B Read Write Address The DMA accesses DMACHB to read or write contents of TXT and BUF as a response to a burst request. This field specifes the start address of the first DMA transfer that follows the burst request. The internal address gets incremented automatically for subsequent accesses. The DMA can transfer 8-bit, 16-bit, or 32-bit words, and must always complete a 16-byte transfer before re-arbitration."]
    #[inline(always)]
    #[must_use]
    pub fn adrchb(&mut self) -> AdrchbW<DmaSpec> {
        AdrchbW::new(self, 12)
    }
    #[doc = "Bits 16:19 - Done Action This field determines the side effects of DMA done. It is allowed to configure this field with an OR-combination of supported enums, with the exception that GATE_TRGAES_ON_CHA and GATE_TRGAES_ON_CHA_DEL must be mutually exclusive"]
    #[inline(always)]
    #[must_use]
    pub fn doneact(&mut self) -> DoneactW<DmaSpec> {
        DoneactW::new(self, 16)
    }
}
#[doc = "Direct Memory Access This register controls the conditions that will generate burst requests on each DMA channel.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dma::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dma::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmaSpec;
impl crate::RegisterSpec for DmaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dma::R`](R) reader structure"]
impl crate::Readable for DmaSpec {}
#[doc = "`write(|w| ..)` method takes [`dma::W`](W) writer structure"]
impl crate::Writable for DmaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DMA to value 0"]
impl crate::Resettable for DmaSpec {
    const RESET_VALUE: u32 = 0;
}
