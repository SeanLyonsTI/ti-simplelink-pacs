#[doc = "Register `IRQMASK` reader"]
pub type R = crate::R<IrqmaskSpec>;
#[doc = "Register `IRQMASK` writer"]
pub type W = crate::W<IrqmaskSpec>;
#[doc = "IRQFLAGS.PTRERR interrupt mask.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ptrerr {
    #[doc = "1: Enable the interrupt mask"]
    En = 1,
    #[doc = "0: Disable the interrupt mask"]
    Dis = 0,
}
impl From<Ptrerr> for bool {
    #[inline(always)]
    fn from(variant: Ptrerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PTRERR` reader - IRQFLAGS.PTRERR interrupt mask."]
pub type PtrerrR = crate::BitReader<Ptrerr>;
impl PtrerrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ptrerr {
        match self.bits {
            true => Ptrerr::En,
            false => Ptrerr::Dis,
        }
    }
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ptrerr::En
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ptrerr::Dis
    }
}
#[doc = "Field `PTRERR` writer - IRQFLAGS.PTRERR interrupt mask."]
pub type PtrerrW<'a, REG> = crate::BitWriter<'a, REG, Ptrerr>;
impl<'a, REG> PtrerrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ptrerr::En)
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ptrerr::Dis)
    }
}
#[doc = "IRQFLAGS.WCLKERR interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wclkerr {
    #[doc = "1: Enable the interrupt mask"]
    En = 1,
    #[doc = "0: Disable the interrupt mask"]
    Dis = 0,
}
impl From<Wclkerr> for bool {
    #[inline(always)]
    fn from(variant: Wclkerr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WCLKERR` reader - IRQFLAGS.WCLKERR interrupt mask"]
pub type WclkerrR = crate::BitReader<Wclkerr>;
impl WclkerrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wclkerr {
        match self.bits {
            true => Wclkerr::En,
            false => Wclkerr::Dis,
        }
    }
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Wclkerr::En
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Wclkerr::Dis
    }
}
#[doc = "Field `WCLKERR` writer - IRQFLAGS.WCLKERR interrupt mask"]
pub type WclkerrW<'a, REG> = crate::BitWriter<'a, REG, Wclkerr>;
impl<'a, REG> WclkerrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Wclkerr::En)
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Wclkerr::Dis)
    }
}
#[doc = "IRQFLAGS.BUSERR interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buserr {
    #[doc = "1: Enable the interrupt mask"]
    En = 1,
    #[doc = "0: Disable the interrupt mask"]
    Dis = 0,
}
impl From<Buserr> for bool {
    #[inline(always)]
    fn from(variant: Buserr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BUSERR` reader - IRQFLAGS.BUSERR interrupt mask"]
pub type BuserrR = crate::BitReader<Buserr>;
impl BuserrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Buserr {
        match self.bits {
            true => Buserr::En,
            false => Buserr::Dis,
        }
    }
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Buserr::En
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Buserr::Dis
    }
}
#[doc = "Field `BUSERR` writer - IRQFLAGS.BUSERR interrupt mask"]
pub type BuserrW<'a, REG> = crate::BitWriter<'a, REG, Buserr>;
impl<'a, REG> BuserrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Buserr::En)
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Buserr::Dis)
    }
}
#[doc = "IRQFLAGS.WCLKTIMEOUT interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wclktimeout {
    #[doc = "1: Enable the interrupt mask"]
    En = 1,
    #[doc = "0: Disable the interrupt mask"]
    Dis = 0,
}
impl From<Wclktimeout> for bool {
    #[inline(always)]
    fn from(variant: Wclktimeout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `WCLKTIMEOUT` reader - IRQFLAGS.WCLKTIMEOUT interrupt mask"]
pub type WclktimeoutR = crate::BitReader<Wclktimeout>;
impl WclktimeoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wclktimeout {
        match self.bits {
            true => Wclktimeout::En,
            false => Wclktimeout::Dis,
        }
    }
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Wclktimeout::En
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Wclktimeout::Dis
    }
}
#[doc = "Field `WCLKTIMEOUT` writer - IRQFLAGS.WCLKTIMEOUT interrupt mask"]
pub type WclktimeoutW<'a, REG> = crate::BitWriter<'a, REG, Wclktimeout>;
impl<'a, REG> WclktimeoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Wclktimeout::En)
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Wclktimeout::Dis)
    }
}
#[doc = "IRQFLAGS.DMAOUT interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmaout {
    #[doc = "1: Enable the interrupt mask"]
    En = 1,
    #[doc = "0: Disable the interrupt mask"]
    Dis = 0,
}
impl From<Dmaout> for bool {
    #[inline(always)]
    fn from(variant: Dmaout) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAOUT` reader - IRQFLAGS.DMAOUT interrupt mask"]
pub type DmaoutR = crate::BitReader<Dmaout>;
impl DmaoutR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dmaout {
        match self.bits {
            true => Dmaout::En,
            false => Dmaout::Dis,
        }
    }
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dmaout::En
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dmaout::Dis
    }
}
#[doc = "Field `DMAOUT` writer - IRQFLAGS.DMAOUT interrupt mask"]
pub type DmaoutW<'a, REG> = crate::BitWriter<'a, REG, Dmaout>;
impl<'a, REG> DmaoutW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dmaout::En)
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dmaout::Dis)
    }
}
#[doc = "IRQFLAGS.DMAIN interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmain {
    #[doc = "1: Enable the interrupt mask"]
    En = 1,
    #[doc = "0: Disable the interrupt mask"]
    Dis = 0,
}
impl From<Dmain> for bool {
    #[inline(always)]
    fn from(variant: Dmain) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAIN` reader - IRQFLAGS.DMAIN interrupt mask"]
pub type DmainR = crate::BitReader<Dmain>;
impl DmainR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dmain {
        match self.bits {
            true => Dmain::En,
            false => Dmain::Dis,
        }
    }
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dmain::En
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dmain::Dis
    }
}
#[doc = "Field `DMAIN` writer - IRQFLAGS.DMAIN interrupt mask"]
pub type DmainW<'a, REG> = crate::BitWriter<'a, REG, Dmain>;
impl<'a, REG> DmainW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dmain::En)
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dmain::Dis)
    }
}
#[doc = "IRQFLAGS.XCNTCAPT interrupt mask\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Xcntcapt {
    #[doc = "1: Enable the interrupt mask"]
    En = 1,
    #[doc = "0: Disable the interrupt mask"]
    Dis = 0,
}
impl From<Xcntcapt> for bool {
    #[inline(always)]
    fn from(variant: Xcntcapt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `XCNTCAPT` reader - IRQFLAGS.XCNTCAPT interrupt mask"]
pub type XcntcaptR = crate::BitReader<Xcntcapt>;
impl XcntcaptR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Xcntcapt {
        match self.bits {
            true => Xcntcapt::En,
            false => Xcntcapt::Dis,
        }
    }
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Xcntcapt::En
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Xcntcapt::Dis
    }
}
#[doc = "Field `XCNTCAPT` writer - IRQFLAGS.XCNTCAPT interrupt mask"]
pub type XcntcaptW<'a, REG> = crate::BitWriter<'a, REG, Xcntcapt>;
impl<'a, REG> XcntcaptW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable the interrupt mask"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Xcntcapt::En)
    }
    #[doc = "Disable the interrupt mask"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Xcntcapt::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - IRQFLAGS.PTRERR interrupt mask."]
    #[inline(always)]
    pub fn ptrerr(&self) -> PtrerrR {
        PtrerrR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - IRQFLAGS.WCLKERR interrupt mask"]
    #[inline(always)]
    pub fn wclkerr(&self) -> WclkerrR {
        WclkerrR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - IRQFLAGS.BUSERR interrupt mask"]
    #[inline(always)]
    pub fn buserr(&self) -> BuserrR {
        BuserrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - IRQFLAGS.WCLKTIMEOUT interrupt mask"]
    #[inline(always)]
    pub fn wclktimeout(&self) -> WclktimeoutR {
        WclktimeoutR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - IRQFLAGS.DMAOUT interrupt mask"]
    #[inline(always)]
    pub fn dmaout(&self) -> DmaoutR {
        DmaoutR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - IRQFLAGS.DMAIN interrupt mask"]
    #[inline(always)]
    pub fn dmain(&self) -> DmainR {
        DmainR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - IRQFLAGS.XCNTCAPT interrupt mask"]
    #[inline(always)]
    pub fn xcntcapt(&self) -> XcntcaptR {
        XcntcaptR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - IRQFLAGS.PTRERR interrupt mask."]
    #[inline(always)]
    #[must_use]
    pub fn ptrerr(&mut self) -> PtrerrW<IrqmaskSpec> {
        PtrerrW::new(self, 0)
    }
    #[doc = "Bit 1 - IRQFLAGS.WCLKERR interrupt mask"]
    #[inline(always)]
    #[must_use]
    pub fn wclkerr(&mut self) -> WclkerrW<IrqmaskSpec> {
        WclkerrW::new(self, 1)
    }
    #[doc = "Bit 2 - IRQFLAGS.BUSERR interrupt mask"]
    #[inline(always)]
    #[must_use]
    pub fn buserr(&mut self) -> BuserrW<IrqmaskSpec> {
        BuserrW::new(self, 2)
    }
    #[doc = "Bit 3 - IRQFLAGS.WCLKTIMEOUT interrupt mask"]
    #[inline(always)]
    #[must_use]
    pub fn wclktimeout(&mut self) -> WclktimeoutW<IrqmaskSpec> {
        WclktimeoutW::new(self, 3)
    }
    #[doc = "Bit 4 - IRQFLAGS.DMAOUT interrupt mask"]
    #[inline(always)]
    #[must_use]
    pub fn dmaout(&mut self) -> DmaoutW<IrqmaskSpec> {
        DmaoutW::new(self, 4)
    }
    #[doc = "Bit 5 - IRQFLAGS.DMAIN interrupt mask"]
    #[inline(always)]
    #[must_use]
    pub fn dmain(&mut self) -> DmainW<IrqmaskSpec> {
        DmainW::new(self, 5)
    }
    #[doc = "Bit 6 - IRQFLAGS.XCNTCAPT interrupt mask"]
    #[inline(always)]
    #[must_use]
    pub fn xcntcapt(&mut self) -> XcntcaptW<IrqmaskSpec> {
        XcntcaptW::new(self, 6)
    }
}
#[doc = "Interrupt Mask Register Selects mask states of the flags in IRQFLAGS that contribute to the I2S_IRQ event.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`irqmask::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`irqmask::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IrqmaskSpec;
impl crate::RegisterSpec for IrqmaskSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`irqmask::R`](R) reader structure"]
impl crate::Readable for IrqmaskSpec {}
#[doc = "`write(|w| ..)` method takes [`irqmask::W`](W) writer structure"]
impl crate::Writable for IrqmaskSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IRQMASK to value 0"]
impl crate::Resettable for IrqmaskSpec {
    const RESET_VALUE: u32 = 0;
}
