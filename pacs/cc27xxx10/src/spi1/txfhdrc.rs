#[doc = "Register `TXFHDRC` reader"]
pub type R = crate::R<TxfhdrcSpec>;
#[doc = "Register `TXFHDRC` writer"]
pub type W = crate::W<TxfhdrcSpec>;
#[doc = "Header enable field. When CSGATE is set to BLK, this bit has to be set by software to enable atomic header feature. When CSGATE is set to UNBLK, this field is set automatically whenever a write to header update registers TXFHDRn occurs.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hdren {
    #[doc = "1: Atomic header update feature enable"]
    En = 1,
    #[doc = "0: Atomic header update feature disable"]
    Dis = 0,
}
impl From<Hdren> for bool {
    #[inline(always)]
    fn from(variant: Hdren) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HDREN` reader - Header enable field. When CSGATE is set to BLK, this bit has to be set by software to enable atomic header feature. When CSGATE is set to UNBLK, this field is set automatically whenever a write to header update registers TXFHDRn occurs."]
pub type HdrenR = crate::BitReader<Hdren>;
impl HdrenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hdren {
        match self.bits {
            true => Hdren::En,
            false => Hdren::Dis,
        }
    }
    #[doc = "Atomic header update feature enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Hdren::En
    }
    #[doc = "Atomic header update feature disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Hdren::Dis
    }
}
#[doc = "Field `HDREN` writer - Header enable field. When CSGATE is set to BLK, this bit has to be set by software to enable atomic header feature. When CSGATE is set to UNBLK, this field is set automatically whenever a write to header update registers TXFHDRn occurs."]
pub type HdrenW<'a, REG> = crate::BitWriter<'a, REG, Hdren>;
impl<'a, REG> HdrenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Atomic header update feature enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Hdren::En)
    }
    #[doc = "Atomic header update feature disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Hdren::Dis)
    }
}
#[doc = "Header Ignored field. When CSGATE is set to BLK, this bit is set when the last Header update register TXFHDRn is written when CS is low or HDRCMT is already set. When CSGATE is set to UNBLK, this bit is set only when the header update register is written when HDRCMT is already set. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hdrign {
    #[doc = "1: Header update is ignored"]
    Set = 1,
    #[doc = "0: Header update is not ignored"]
    Clr = 0,
}
impl From<Hdrign> for bool {
    #[inline(always)]
    fn from(variant: Hdrign) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HDRIGN` reader - Header Ignored field. When CSGATE is set to BLK, this bit is set when the last Header update register TXFHDRn is written when CS is low or HDRCMT is already set. When CSGATE is set to UNBLK, this bit is set only when the header update register is written when HDRCMT is already set. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear."]
pub type HdrignR = crate::BitReader<Hdrign>;
impl HdrignR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hdrign {
        match self.bits {
            true => Hdrign::Set,
            false => Hdrign::Clr,
        }
    }
    #[doc = "Header update is ignored"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Hdrign::Set
    }
    #[doc = "Header update is not ignored"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Hdrign::Clr
    }
}
#[doc = "Field `HDRIGN` writer - Header Ignored field. When CSGATE is set to BLK, this bit is set when the last Header update register TXFHDRn is written when CS is low or HDRCMT is already set. When CSGATE is set to UNBLK, this bit is set only when the header update register is written when HDRCMT is already set. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear."]
pub type HdrignW<'a, REG> = crate::BitWriter<'a, REG, Hdrign>;
impl<'a, REG> HdrignW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Header update is ignored"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Hdrign::Set)
    }
    #[doc = "Header update is not ignored"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Hdrign::Clr)
    }
}
#[doc = "Header Committed field. This bit is set when the HDREN bit is set and CS is sampled low. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hdrcmt {
    #[doc = "1: Header update is committed"]
    Set = 1,
    #[doc = "0: Header update is not committed"]
    Clr = 0,
}
impl From<Hdrcmt> for bool {
    #[inline(always)]
    fn from(variant: Hdrcmt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `HDRCMT` reader - Header Committed field. This bit is set when the HDREN bit is set and CS is sampled low. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear."]
pub type HdrcmtR = crate::BitReader<Hdrcmt>;
impl HdrcmtR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Hdrcmt {
        match self.bits {
            true => Hdrcmt::Set,
            false => Hdrcmt::Clr,
        }
    }
    #[doc = "Header update is committed"]
    #[inline(always)]
    pub fn is_set(&self) -> bool {
        *self == Hdrcmt::Set
    }
    #[doc = "Header update is not committed"]
    #[inline(always)]
    pub fn is_clr(&self) -> bool {
        *self == Hdrcmt::Clr
    }
}
#[doc = "Field `HDRCMT` writer - Header Committed field. This bit is set when the HDREN bit is set and CS is sampled low. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear."]
pub type HdrcmtW<'a, REG> = crate::BitWriter<'a, REG, Hdrcmt>;
impl<'a, REG> HdrcmtW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Header update is committed"]
    #[inline(always)]
    pub fn set_(self) -> &'a mut crate::W<REG> {
        self.variant(Hdrcmt::Set)
    }
    #[doc = "Header update is not committed"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Hdrcmt::Clr)
    }
}
#[doc = "Chip Select Gating control register. If this bit is set, header update register writes are blocked when chip select (CS) is active low, and HDRIGN bit is set. This bit resets to 0.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Csgate {
    #[doc = "1: Header update register writes are blocked when CS is active (low)"]
    Blk = 1,
    #[doc = "0: The first header update register write is not blocked based on CS active status (low). If no header update occurred when CS was high (inactive), the first header update is allowed when CS is low (active), and the HDRCMT bit is set. The use case is for the external controller to ensure that the SCLK is not driven during this header update. If the header is already updated when CS is high and inactive, HDRCMT is set immediately when CS drops to active low state, and header writes when CS is low are ignored even if this UNBLK bit is set."]
    Unblk = 0,
}
impl From<Csgate> for bool {
    #[inline(always)]
    fn from(variant: Csgate) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CSGATE` reader - Chip Select Gating control register. If this bit is set, header update register writes are blocked when chip select (CS) is active low, and HDRIGN bit is set. This bit resets to 0."]
pub type CsgateR = crate::BitReader<Csgate>;
impl CsgateR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Csgate {
        match self.bits {
            true => Csgate::Blk,
            false => Csgate::Unblk,
        }
    }
    #[doc = "Header update register writes are blocked when CS is active (low)"]
    #[inline(always)]
    pub fn is_blk(&self) -> bool {
        *self == Csgate::Blk
    }
    #[doc = "The first header update register write is not blocked based on CS active status (low). If no header update occurred when CS was high (inactive), the first header update is allowed when CS is low (active), and the HDRCMT bit is set. The use case is for the external controller to ensure that the SCLK is not driven during this header update. If the header is already updated when CS is high and inactive, HDRCMT is set immediately when CS drops to active low state, and header writes when CS is low are ignored even if this UNBLK bit is set."]
    #[inline(always)]
    pub fn is_unblk(&self) -> bool {
        *self == Csgate::Unblk
    }
}
#[doc = "Field `CSGATE` writer - Chip Select Gating control register. If this bit is set, header update register writes are blocked when chip select (CS) is active low, and HDRIGN bit is set. This bit resets to 0."]
pub type CsgateW<'a, REG> = crate::BitWriter<'a, REG, Csgate>;
impl<'a, REG> CsgateW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Header update register writes are blocked when CS is active (low)"]
    #[inline(always)]
    pub fn blk(self) -> &'a mut crate::W<REG> {
        self.variant(Csgate::Blk)
    }
    #[doc = "The first header update register write is not blocked based on CS active status (low). If no header update occurred when CS was high (inactive), the first header update is allowed when CS is low (active), and the HDRCMT bit is set. The use case is for the external controller to ensure that the SCLK is not driven during this header update. If the header is already updated when CS is high and inactive, HDRCMT is set immediately when CS drops to active low state, and header writes when CS is low are ignored even if this UNBLK bit is set."]
    #[inline(always)]
    pub fn unblk(self) -> &'a mut crate::W<REG> {
        self.variant(Csgate::Unblk)
    }
}
impl R {
    #[doc = "Bit 0 - Header enable field. When CSGATE is set to BLK, this bit has to be set by software to enable atomic header feature. When CSGATE is set to UNBLK, this field is set automatically whenever a write to header update registers TXFHDRn occurs."]
    #[inline(always)]
    pub fn hdren(&self) -> HdrenR {
        HdrenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Header Ignored field. When CSGATE is set to BLK, this bit is set when the last Header update register TXFHDRn is written when CS is low or HDRCMT is already set. When CSGATE is set to UNBLK, this bit is set only when the header update register is written when HDRCMT is already set. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear."]
    #[inline(always)]
    pub fn hdrign(&self) -> HdrignR {
        HdrignR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Header Committed field. This bit is set when the HDREN bit is set and CS is sampled low. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear."]
    #[inline(always)]
    pub fn hdrcmt(&self) -> HdrcmtR {
        HdrcmtR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Chip Select Gating control register. If this bit is set, header update register writes are blocked when chip select (CS) is active low, and HDRIGN bit is set. This bit resets to 0."]
    #[inline(always)]
    pub fn csgate(&self) -> CsgateR {
        CsgateR::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Header enable field. When CSGATE is set to BLK, this bit has to be set by software to enable atomic header feature. When CSGATE is set to UNBLK, this field is set automatically whenever a write to header update registers TXFHDRn occurs."]
    #[inline(always)]
    #[must_use]
    pub fn hdren(&mut self) -> HdrenW<TxfhdrcSpec> {
        HdrenW::new(self, 0)
    }
    #[doc = "Bit 1 - Header Ignored field. When CSGATE is set to BLK, this bit is set when the last Header update register TXFHDRn is written when CS is low or HDRCMT is already set. When CSGATE is set to UNBLK, this bit is set only when the header update register is written when HDRCMT is already set. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear."]
    #[inline(always)]
    #[must_use]
    pub fn hdrign(&mut self) -> HdrignW<TxfhdrcSpec> {
        HdrignW::new(self, 1)
    }
    #[doc = "Bit 2 - Header Committed field. This bit is set when the HDREN bit is set and CS is sampled low. This bit remains 0 otherwise. When set, this bit can be written to a value of 0 to clear."]
    #[inline(always)]
    #[must_use]
    pub fn hdrcmt(&mut self) -> HdrcmtW<TxfhdrcSpec> {
        HdrcmtW::new(self, 2)
    }
    #[doc = "Bit 3 - Chip Select Gating control register. If this bit is set, header update register writes are blocked when chip select (CS) is active low, and HDRIGN bit is set. This bit resets to 0."]
    #[inline(always)]
    #[must_use]
    pub fn csgate(&mut self) -> CsgateW<TxfhdrcSpec> {
        CsgateW::new(self, 3)
    }
}
#[doc = "Atomic Header Control register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txfhdrc::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txfhdrc::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxfhdrcSpec;
impl crate::RegisterSpec for TxfhdrcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txfhdrc::R`](R) reader structure"]
impl crate::Readable for TxfhdrcSpec {}
#[doc = "`write(|w| ..)` method takes [`txfhdrc::W`](W) writer structure"]
impl crate::Writable for TxfhdrcSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TXFHDRC to value 0"]
impl crate::Resettable for TxfhdrcSpec {
    const RESET_VALUE: u32 = 0;
}
