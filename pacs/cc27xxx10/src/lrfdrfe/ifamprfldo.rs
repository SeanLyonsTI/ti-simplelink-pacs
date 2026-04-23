#[doc = "Register `IFAMPRFLDO` reader"]
pub type R = crate::R<IfamprfldoSpec>;
#[doc = "Register `IFAMPRFLDO` writer"]
pub type W = crate::W<IfamprfldoSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ifamp {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ifamp> for bool {
    #[inline(always)]
    fn from(variant: Ifamp) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IFAMP` reader - Internal. Only to be used through TI provided API."]
pub type IfampR = crate::BitReader<Ifamp>;
impl IfampR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ifamp {
        match self.bits {
            true => Ifamp::En,
            false => Ifamp::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ifamp::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ifamp::Dis
    }
}
#[doc = "Field `IFAMP` writer - Internal. Only to be used through TI provided API."]
pub type IfampW<'a, REG> = crate::BitWriter<'a, REG, Ifamp>;
impl<'a, REG> IfampW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ifamp::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ifamp::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ifampib {
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Max = 7,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Ifampib> for u8 {
    #[inline(always)]
    fn from(variant: Ifampib) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ifampib {
    type Ux = u8;
}
impl crate::IsEnum for Ifampib {}
#[doc = "Field `IFAMPIB` reader - Internal. Only to be used through TI provided API."]
pub type IfampibR = crate::FieldReader<Ifampib>;
impl IfampibR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ifampib> {
        match self.bits {
            7 => Some(Ifampib::Max),
            0 => Some(Ifampib::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Ifampib::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Ifampib::Min
    }
}
#[doc = "Field `IFAMPIB` writer - Internal. Only to be used through TI provided API."]
pub type IfampibW<'a, REG> = crate::FieldWriter<'a, REG, 3, Ifampib>;
impl<'a, REG> IfampibW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Ifampib::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Ifampib::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Aafcap {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Max = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Aafcap> for u8 {
    #[inline(always)]
    fn from(variant: Aafcap) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Aafcap {
    type Ux = u8;
}
impl crate::IsEnum for Aafcap {}
#[doc = "Field `AAFCAP` reader - Internal. Only to be used through TI provided API."]
pub type AafcapR = crate::FieldReader<Aafcap>;
impl AafcapR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Aafcap> {
        match self.bits {
            15 => Some(Aafcap::Max),
            0 => Some(Aafcap::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Aafcap::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Aafcap::Min
    }
}
#[doc = "Field `AAFCAP` writer - Internal. Only to be used through TI provided API."]
pub type AafcapW<'a, REG> = crate::FieldWriter<'a, REG, 4, Aafcap>;
impl<'a, REG> AafcapW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Aafcap::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Aafcap::Min)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum En {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<En> for bool {
    #[inline(always)]
    fn from(variant: En) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EN` reader - Internal. Only to be used through TI provided API."]
pub type EnR = crate::BitReader<En>;
impl EnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> En {
        match self.bits {
            true => En::En,
            false => En::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == En::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == En::Dis
    }
}
#[doc = "Field `EN` writer - Internal. Only to be used through TI provided API."]
pub type EnW<'a, REG> = crate::BitWriter<'a, REG, En>;
impl<'a, REG> EnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(En::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(En::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Trim {
    #[doc = "127: Internal. Only to be used through TI provided API."]
    Bypass = 127,
    #[doc = "126: Internal. Only to be used through TI provided API."]
    Max = 126,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Min = 0,
}
impl From<Trim> for u8 {
    #[inline(always)]
    fn from(variant: Trim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Trim {
    type Ux = u8;
}
impl crate::IsEnum for Trim {}
#[doc = "Field `TRIM` reader - Internal. Only to be used through TI provided API."]
pub type TrimR = crate::FieldReader<Trim>;
impl TrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Trim> {
        match self.bits {
            127 => Some(Trim::Bypass),
            126 => Some(Trim::Max),
            0 => Some(Trim::Min),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bypass(&self) -> bool {
        *self == Trim::Bypass
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Trim::Max
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Trim::Min
    }
}
#[doc = "Field `TRIM` writer - Internal. Only to be used through TI provided API."]
pub type TrimW<'a, REG> = crate::FieldWriter<'a, REG, 7, Trim>;
impl<'a, REG> TrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bypass(self) -> &'a mut crate::W<REG> {
        self.variant(Trim::Bypass)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn max(self) -> &'a mut crate::W<REG> {
        self.variant(Trim::Max)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn min(self) -> &'a mut crate::W<REG> {
        self.variant(Trim::Min)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifamp(&self) -> IfampR {
        IfampR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ifampib(&self) -> IfampibR {
        IfampibR::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn aafcap(&self) -> AafcapR {
        AafcapR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 9:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn trim(&self) -> TrimR {
        TrimR::new(((self.bits >> 9) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifamp(&mut self) -> IfampW<IfamprfldoSpec> {
        IfampW::new(self, 0)
    }
    #[doc = "Bits 1:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ifampib(&mut self) -> IfampibW<IfamprfldoSpec> {
        IfampibW::new(self, 1)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn aafcap(&mut self) -> AafcapW<IfamprfldoSpec> {
        AafcapW::new(self, 4)
    }
    #[doc = "Bit 8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn en(&mut self) -> EnW<IfamprfldoSpec> {
        EnW::new(self, 8)
    }
    #[doc = "Bits 9:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn trim(&mut self) -> TrimW<IfamprfldoSpec> {
        TrimW::new(self, 9)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ifamprfldo::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ifamprfldo::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct IfamprfldoSpec;
impl crate::RegisterSpec for IfamprfldoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ifamprfldo::R`](R) reader structure"]
impl crate::Readable for IfamprfldoSpec {}
#[doc = "`write(|w| ..)` method takes [`ifamprfldo::W`](W) writer structure"]
impl crate::Writable for IfamprfldoSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets IFAMPRFLDO to value 0"]
impl crate::Resettable for IfamprfldoSpec {
    const RESET_VALUE: u32 = 0;
}
