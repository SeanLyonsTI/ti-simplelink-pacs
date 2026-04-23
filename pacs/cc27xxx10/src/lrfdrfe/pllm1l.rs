#[doc = "Register `PLLM1L` reader"]
pub type R = crate::R<Pllm1lSpec>;
#[doc = "Register `PLLM1L` writer"]
pub type W = crate::W<Pllm1lSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Spare0 {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Allones = 3,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Spare0> for u8 {
    #[inline(always)]
    fn from(variant: Spare0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Spare0 {
    type Ux = u8;
}
impl crate::IsEnum for Spare0 {}
#[doc = "Field `SPARE0` reader - Internal. Only to be used through TI provided API."]
pub type Spare0R = crate::FieldReader<Spare0>;
impl Spare0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Spare0> {
        match self.bits {
            3 => Some(Spare0::Allones),
            0 => Some(Spare0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Spare0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Spare0::Allzeros
    }
}
#[doc = "Field `SPARE0` writer - Internal. Only to be used through TI provided API."]
pub type Spare0W<'a, REG> = crate::FieldWriter<'a, REG, 2, Spare0>;
impl<'a, REG> Spare0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Spare0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Spare0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Vallsb {
    #[doc = "16383: Internal. Only to be used through TI provided API."]
    Allones = 16383,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Vallsb> for u16 {
    #[inline(always)]
    fn from(variant: Vallsb) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Vallsb {
    type Ux = u16;
}
impl crate::IsEnum for Vallsb {}
#[doc = "Field `VALLSB` reader - Internal. Only to be used through TI provided API."]
pub type VallsbR = crate::FieldReader<Vallsb>;
impl VallsbR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Vallsb> {
        match self.bits {
            16383 => Some(Vallsb::Allones),
            0 => Some(Vallsb::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Vallsb::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Vallsb::Allzeros
    }
}
#[doc = "Field `VALLSB` writer - Internal. Only to be used through TI provided API."]
pub type VallsbW<'a, REG> = crate::FieldWriter<'a, REG, 14, Vallsb>;
impl<'a, REG> VallsbW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Vallsb::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Vallsb::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn spare0(&self) -> Spare0R {
        Spare0R::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vallsb(&self) -> VallsbR {
        VallsbR::new(((self.bits >> 2) & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn spare0(&mut self) -> Spare0W<Pllm1lSpec> {
        Spare0W::new(self, 0)
    }
    #[doc = "Bits 2:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vallsb(&mut self) -> VallsbW<Pllm1lSpec> {
        VallsbW::new(self, 2)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`pllm1l::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`pllm1l::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Pllm1lSpec;
impl crate::RegisterSpec for Pllm1lSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pllm1l::R`](R) reader structure"]
impl crate::Readable for Pllm1lSpec {}
#[doc = "`write(|w| ..)` method takes [`pllm1l::W`](W) writer structure"]
impl crate::Writable for Pllm1lSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets PLLM1L to value 0"]
impl crate::Resettable for Pllm1lSpec {
    const RESET_VALUE: u32 = 0;
}
