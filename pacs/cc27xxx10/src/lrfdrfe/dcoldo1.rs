#[doc = "Register `DCOLDO1` reader"]
pub type R = crate::R<Dcoldo1Spec>;
#[doc = "Register `DCOLDO1` writer"]
pub type W = crate::W<Dcoldo1Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Atst {
    #[doc = "32: Internal. Only to be used through TI provided API."]
    Vssana = 32,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    FirstOut = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    LdoOut = 0,
}
impl From<Atst> for u8 {
    #[inline(always)]
    fn from(variant: Atst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Atst {
    type Ux = u8;
}
impl crate::IsEnum for Atst {}
#[doc = "Field `ATST` reader - Internal. Only to be used through TI provided API."]
pub type AtstR = crate::FieldReader<Atst>;
impl AtstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Atst> {
        match self.bits {
            32 => Some(Atst::Vssana),
            1 => Some(Atst::FirstOut),
            0 => Some(Atst::LdoOut),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_vssana(&self) -> bool {
        *self == Atst::Vssana
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_first_out(&self) -> bool {
        *self == Atst::FirstOut
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ldo_out(&self) -> bool {
        *self == Atst::LdoOut
    }
}
#[doc = "Field `ATST` writer - Internal. Only to be used through TI provided API."]
pub type AtstW<'a, REG> = crate::FieldWriter<'a, REG, 6, Atst>;
impl<'a, REG> AtstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vssana(self) -> &'a mut crate::W<REG> {
        self.variant(Atst::Vssana)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn first_out(self) -> &'a mut crate::W<REG> {
        self.variant(Atst::FirstOut)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ldo_out(self) -> &'a mut crate::W<REG> {
        self.variant(Atst::LdoOut)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chrgfilt {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Chrgfilt> for bool {
    #[inline(always)]
    fn from(variant: Chrgfilt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CHRGFILT` reader - Internal. Only to be used through TI provided API."]
pub type ChrgfiltR = crate::BitReader<Chrgfilt>;
impl ChrgfiltR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Chrgfilt {
        match self.bits {
            true => Chrgfilt::En,
            false => Chrgfilt::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Chrgfilt::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Chrgfilt::Dis
    }
}
#[doc = "Field `CHRGFILT` writer - Internal. Only to be used through TI provided API."]
pub type ChrgfiltW<'a, REG> = crate::BitWriter<'a, REG, Chrgfilt>;
impl<'a, REG> ChrgfiltW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Chrgfilt::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Chrgfilt::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perfm {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Perfm> for bool {
    #[inline(always)]
    fn from(variant: Perfm) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PERFM` reader - Internal. Only to be used through TI provided API."]
pub type PerfmR = crate::BitReader<Perfm>;
impl PerfmR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Perfm {
        match self.bits {
            true => Perfm::En,
            false => Perfm::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Perfm::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Perfm::Dis
    }
}
#[doc = "Field `PERFM` writer - Internal. Only to be used through TI provided API."]
pub type PerfmW<'a, REG> = crate::BitWriter<'a, REG, Perfm>;
impl<'a, REG> PerfmW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Perfm::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Perfm::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Divatst {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Divatst> for u8 {
    #[inline(always)]
    fn from(variant: Divatst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Divatst {
    type Ux = u8;
}
impl crate::IsEnum for Divatst {}
#[doc = "Field `DIVATST` reader - Internal. Only to be used through TI provided API."]
pub type DivatstR = crate::FieldReader<Divatst>;
impl DivatstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Divatst> {
        match self.bits {
            3 => Some(Divatst::Ones),
            0 => Some(Divatst::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Divatst::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Divatst::Zeros
    }
}
#[doc = "Field `DIVATST` writer - Internal. Only to be used through TI provided API."]
pub type DivatstW<'a, REG> = crate::FieldWriter<'a, REG, 2, Divatst>;
impl<'a, REG> DivatstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Divatst::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Divatst::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refsrc {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Baw = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Xtal = 0,
}
impl From<Refsrc> for bool {
    #[inline(always)]
    fn from(variant: Refsrc) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `REFSRC` reader - Internal. Only to be used through TI provided API."]
pub type RefsrcR = crate::BitReader<Refsrc>;
impl RefsrcR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Refsrc {
        match self.bits {
            true => Refsrc::Baw,
            false => Refsrc::Xtal,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_baw(&self) -> bool {
        *self == Refsrc::Baw
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == Refsrc::Xtal
    }
}
#[doc = "Field `REFSRC` writer - Internal. Only to be used through TI provided API."]
pub type RefsrcW<'a, REG> = crate::BitWriter<'a, REG, Refsrc>;
impl<'a, REG> RefsrcW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn baw(self) -> &'a mut crate::W<REG> {
        self.variant(Refsrc::Baw)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut crate::W<REG> {
        self.variant(Refsrc::Xtal)
    }
}
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn atst(&self) -> AtstR {
        AtstR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn chrgfilt(&self) -> ChrgfiltR {
        ChrgfiltR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn perfm(&self) -> PerfmR {
        PerfmR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn divatst(&self) -> DivatstR {
        DivatstR::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refsrc(&self) -> RefsrcR {
        RefsrcR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn atst(&mut self) -> AtstW<Dcoldo1Spec> {
        AtstW::new(self, 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn chrgfilt(&mut self) -> ChrgfiltW<Dcoldo1Spec> {
        ChrgfiltW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn perfm(&mut self) -> PerfmW<Dcoldo1Spec> {
        PerfmW::new(self, 7)
    }
    #[doc = "Bits 8:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn divatst(&mut self) -> DivatstW<Dcoldo1Spec> {
        DivatstW::new(self, 8)
    }
    #[doc = "Bit 10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn refsrc(&mut self) -> RefsrcW<Dcoldo1Spec> {
        RefsrcW::new(self, 10)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoldo1::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoldo1::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dcoldo1Spec;
impl crate::RegisterSpec for Dcoldo1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcoldo1::R`](R) reader structure"]
impl crate::Readable for Dcoldo1Spec {}
#[doc = "`write(|w| ..)` method takes [`dcoldo1::W`](W) writer structure"]
impl crate::Writable for Dcoldo1Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DCOLDO1 to value 0"]
impl crate::Resettable for Dcoldo1Spec {
    const RESET_VALUE: u32 = 0;
}
