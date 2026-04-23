#[doc = "Register `BAUD_MODSOFTTX` reader"]
pub type R = crate::R<BaudModsofttxSpec>;
#[doc = "Register `BAUD_MODSOFTTX` writer"]
pub type W = crate::W<BaudModsofttxSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Softsymbol {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Softsymbol> for u8 {
    #[inline(always)]
    fn from(variant: Softsymbol) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Softsymbol {
    type Ux = u8;
}
impl crate::IsEnum for Softsymbol {}
#[doc = "Field `SOFTSYMBOL` reader - Internal. Only to be used through TI provided API."]
pub type SoftsymbolR = crate::FieldReader<Softsymbol>;
impl SoftsymbolR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Softsymbol> {
        match self.bits {
            15 => Some(Softsymbol::Allones),
            0 => Some(Softsymbol::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Softsymbol::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Softsymbol::Allzeros
    }
}
#[doc = "Field `SOFTSYMBOL` writer - Internal. Only to be used through TI provided API."]
pub type SoftsymbolW<'a, REG> = crate::FieldWriter<'a, REG, 4, Softsymbol>;
impl<'a, REG> SoftsymbolW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Softsymbol::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Softsymbol::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Rateword {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Rateword> for u16 {
    #[inline(always)]
    fn from(variant: Rateword) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rateword {
    type Ux = u16;
}
impl crate::IsEnum for Rateword {}
#[doc = "Field `RATEWORD` reader - Internal. Only to be used through TI provided API."]
pub type RatewordR = crate::FieldReader<Rateword>;
impl RatewordR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rateword> {
        match self.bits {
            65535 => Some(Rateword::Allones),
            0 => Some(Rateword::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Rateword::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Rateword::Allzeros
    }
}
#[doc = "Field `RATEWORD` writer - Internal. Only to be used through TI provided API."]
pub type RatewordW<'a, REG> = crate::FieldWriter<'a, REG, 16, Rateword>;
impl<'a, REG> RatewordW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Rateword::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Rateword::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn softsymbol(&self) -> SoftsymbolR {
        SoftsymbolR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rateword(&self) -> RatewordR {
        RatewordR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn softsymbol(&mut self) -> SoftsymbolW<BaudModsofttxSpec> {
        SoftsymbolW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rateword(&mut self) -> RatewordW<BaudModsofttxSpec> {
        RatewordW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`baud_modsofttx::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`baud_modsofttx::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BaudModsofttxSpec;
impl crate::RegisterSpec for BaudModsofttxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`baud_modsofttx::R`](R) reader structure"]
impl crate::Readable for BaudModsofttxSpec {}
#[doc = "`write(|w| ..)` method takes [`baud_modsofttx::W`](W) writer structure"]
impl crate::Writable for BaudModsofttxSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets BAUD_MODSOFTTX to value 0"]
impl crate::Resettable for BaudModsofttxSpec {
    const RESET_VALUE: u32 = 0;
}
