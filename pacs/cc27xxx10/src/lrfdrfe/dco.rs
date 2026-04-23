#[doc = "Register `DCO` reader"]
pub type R = crate::R<DcoSpec>;
#[doc = "Register `DCO` writer"]
pub type W = crate::W<DcoSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crscapcm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Reduced = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Default = 0,
}
impl From<Crscapcm> for bool {
    #[inline(always)]
    fn from(variant: Crscapcm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CRSCAPCM` reader - Internal. Only to be used through TI provided API."]
pub type CrscapcmR = crate::BitReader<Crscapcm>;
impl CrscapcmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Crscapcm {
        match self.bits {
            true => Crscapcm::Reduced,
            false => Crscapcm::Default,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_reduced(&self) -> bool {
        *self == Crscapcm::Reduced
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_default(&self) -> bool {
        *self == Crscapcm::Default
    }
}
#[doc = "Field `CRSCAPCM` writer - Internal. Only to be used through TI provided API."]
pub type CrscapcmW<'a, REG> = crate::BitWriter<'a, REG, Crscapcm>;
impl<'a, REG> CrscapcmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reduced(self) -> &'a mut crate::W<REG> {
        self.variant(Crscapcm::Reduced)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn default(self) -> &'a mut crate::W<REG> {
        self.variant(Crscapcm::Default)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cnrcap {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    _50mhz = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Default = 0,
}
impl From<Cnrcap> for bool {
    #[inline(always)]
    fn from(variant: Cnrcap) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CNRCAP` reader - Internal. Only to be used through TI provided API."]
pub type CnrcapR = crate::BitReader<Cnrcap>;
impl CnrcapR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cnrcap {
        match self.bits {
            true => Cnrcap::_50mhz,
            false => Cnrcap::Default,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_50mhz(&self) -> bool {
        *self == Cnrcap::_50mhz
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_default(&self) -> bool {
        *self == Cnrcap::Default
    }
}
#[doc = "Field `CNRCAP` writer - Internal. Only to be used through TI provided API."]
pub type CnrcapW<'a, REG> = crate::BitWriter<'a, REG, Cnrcap>;
impl<'a, REG> CnrcapW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn _50mhz(self) -> &'a mut crate::W<REG> {
        self.variant(Cnrcap::_50mhz)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn default(self) -> &'a mut crate::W<REG> {
        self.variant(Cnrcap::Default)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rtrimcap {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rtrimcap> for bool {
    #[inline(always)]
    fn from(variant: Rtrimcap) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RTRIMCAP` reader - Internal. Only to be used through TI provided API."]
pub type RtrimcapR = crate::BitReader<Rtrimcap>;
impl RtrimcapR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rtrimcap {
        match self.bits {
            true => Rtrimcap::En,
            false => Rtrimcap::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rtrimcap::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rtrimcap::Dis
    }
}
#[doc = "Field `RTRIMCAP` writer - Internal. Only to be used through TI provided API."]
pub type RtrimcapW<'a, REG> = crate::BitWriter<'a, REG, Rtrimcap>;
impl<'a, REG> RtrimcapW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rtrimcap::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rtrimcap::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Tailrestrim {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Tailrestrim> for u8 {
    #[inline(always)]
    fn from(variant: Tailrestrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Tailrestrim {
    type Ux = u8;
}
impl crate::IsEnum for Tailrestrim {}
#[doc = "Field `TAILRESTRIM` reader - Internal. Only to be used through TI provided API."]
pub type TailrestrimR = crate::FieldReader<Tailrestrim>;
impl TailrestrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Tailrestrim> {
        match self.bits {
            15 => Some(Tailrestrim::Allones),
            0 => Some(Tailrestrim::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Tailrestrim::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Tailrestrim::Allzeros
    }
}
#[doc = "Field `TAILRESTRIM` writer - Internal. Only to be used through TI provided API."]
pub type TailrestrimW<'a, REG> = crate::FieldWriter<'a, REG, 4, Tailrestrim>;
impl<'a, REG> TailrestrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Tailrestrim::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Tailrestrim::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare7 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Spare7> for u8 {
    #[inline(always)]
    fn from(variant: Spare7) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare7 {
    type Ux = u8;
}
impl crate::IsEnum for Spare7 {}
#[doc = "Field `SPARE7` reader - Internal. Only to be used through TI provided API."]
pub type Spare7R = crate::FieldReader<Spare7>;
impl Spare7R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare7> {
        match self.bits {
            1 => Some(Spare7::One),
            0 => Some(Spare7::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Spare7::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Spare7::Zero
    }
}
#[doc = "Field `SPARE7` writer - Internal. Only to be used through TI provided API."]
pub type Spare7W<'a, REG> = crate::FieldWriter<'a, REG, 2, Spare7>;
impl<'a, REG> Spare7W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn one(self) -> &'a mut crate::W<REG> {
        self.variant(Spare7::One)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Spare7::Zero)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mtdcspare {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Dis = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    En = 0,
}
impl From<Mtdcspare> for u8 {
    #[inline(always)]
    fn from(variant: Mtdcspare) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mtdcspare {
    type Ux = u8;
}
impl crate::IsEnum for Mtdcspare {}
#[doc = "Field `MTDCSPARE` reader - Internal. Only to be used through TI provided API."]
pub type MtdcspareR = crate::FieldReader<Mtdcspare>;
impl MtdcspareR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mtdcspare> {
        match self.bits {
            1 => Some(Mtdcspare::Dis),
            0 => Some(Mtdcspare::En),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Mtdcspare::Dis
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Mtdcspare::En
    }
}
#[doc = "Field `MTDCSPARE` writer - Internal. Only to be used through TI provided API."]
pub type MtdcspareW<'a, REG> = crate::FieldWriter<'a, REG, 2, Mtdcspare>;
impl<'a, REG> MtdcspareW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdcspare::Dis)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Mtdcspare::En)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crscapcm(&self) -> CrscapcmR {
        CrscapcmR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn cnrcap(&self) -> CnrcapR {
        CnrcapR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rtrimcap(&self) -> RtrimcapR {
        RtrimcapR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tailrestrim(&self) -> TailrestrimR {
        TailrestrimR::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bits 7:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare7(&self) -> Spare7R {
        Spare7R::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mtdcspare(&self) -> MtdcspareR {
        MtdcspareR::new(((self.bits >> 9) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn crscapcm(&mut self) -> CrscapcmW<DcoSpec> {
        CrscapcmW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn cnrcap(&mut self) -> CnrcapW<DcoSpec> {
        CnrcapW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rtrimcap(&mut self) -> RtrimcapW<DcoSpec> {
        RtrimcapW::new(self, 2)
    }
    #[doc = "Bits 3:6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn tailrestrim(&mut self) -> TailrestrimW<DcoSpec> {
        TailrestrimW::new(self, 3)
    }
    #[doc = "Bits 7:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare7(&mut self) -> Spare7W<DcoSpec> {
        Spare7W::new(self, 7)
    }
    #[doc = "Bits 9:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mtdcspare(&mut self) -> MtdcspareW<DcoSpec> {
        MtdcspareW::new(self, 9)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dco::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dco::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DcoSpec;
impl crate::RegisterSpec for DcoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dco::R`](R) reader structure"]
impl crate::Readable for DcoSpec {}
#[doc = "`write(|w| ..)` method takes [`dco::W`](W) writer structure"]
impl crate::Writable for DcoSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DCO to value 0"]
impl crate::Resettable for DcoSpec {
    const RESET_VALUE: u32 = 0;
}
