#[doc = "Register `PRE3` reader"]
pub type R = crate::R<Pre3Spec>;
#[doc = "Register `PRE3` writer"]
pub type W = crate::W<Pre3Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Midcaldivmsb {
    #[doc = "31: Internal. Only to be used through TI provided API."]
    Allones = 31,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Midcaldivmsb> for u8 {
    #[inline(always)]
    fn from(variant: Midcaldivmsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Midcaldivmsb {
    type Ux = u8;
}
impl crate::IsEnum for Midcaldivmsb {}
#[doc = "Field `MIDCALDIVMSB` reader - Internal. Only to be used through TI provided API."]
pub type MidcaldivmsbR = crate::FieldReader<Midcaldivmsb>;
impl MidcaldivmsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Midcaldivmsb> {
        match self.bits {
            31 => Some(Midcaldivmsb::Allones),
            0 => Some(Midcaldivmsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Midcaldivmsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Midcaldivmsb::Allzeros
    }
}
#[doc = "Field `MIDCALDIVMSB` writer - Internal. Only to be used through TI provided API."]
pub type MidcaldivmsbW<'a, REG> = crate::FieldWriter<'a, REG, 5, Midcaldivmsb>;
impl<'a, REG> MidcaldivmsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Midcaldivmsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Midcaldivmsb::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Finecaldiv {
    #[doc = "2047: Internal. Only to be used through TI provided API."]
    Allones = 2047,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Finecaldiv> for u16 {
    #[inline(always)]
    fn from(variant: Finecaldiv) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Finecaldiv {
    type Ux = u16;
}
impl crate::IsEnum for Finecaldiv {}
#[doc = "Field `FINECALDIV` reader - Internal. Only to be used through TI provided API."]
pub type FinecaldivR = crate::FieldReader<Finecaldiv>;
impl FinecaldivR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Finecaldiv> {
        match self.bits {
            2047 => Some(Finecaldiv::Allones),
            0 => Some(Finecaldiv::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Finecaldiv::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Finecaldiv::Allzeros
    }
}
#[doc = "Field `FINECALDIV` writer - Internal. Only to be used through TI provided API."]
pub type FinecaldivW<'a, REG> = crate::FieldWriter<'a, REG, 11, Finecaldiv>;
impl<'a, REG> FinecaldivW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Finecaldiv::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Finecaldiv::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn midcaldivmsb(&self) -> MidcaldivmsbR {
        MidcaldivmsbR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn finecaldiv(&self) -> FinecaldivR {
        FinecaldivR::new(((self.bits >> 5) & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn midcaldivmsb(&mut self) -> MidcaldivmsbW<Pre3Spec> {
        MidcaldivmsbW::new(self, 0)
    }
    #[doc = "Bits 5:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn finecaldiv(&mut self) -> FinecaldivW<Pre3Spec> {
        FinecaldivW::new(self, 5)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pre3::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pre3::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pre3Spec;
impl crate::RegisterSpec for Pre3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pre3::R`](R) reader structure"]
impl crate::Readable for Pre3Spec {}
#[doc = "`write(|w| ..)` method takes [`pre3::W`](W) writer structure"]
impl crate::Writable for Pre3Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PRE3 to value 0"]
impl crate::Resettable for Pre3Spec {
    const RESET_VALUE: u32 = 0;
}
