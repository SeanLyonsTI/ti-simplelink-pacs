#[doc = "Register `LFSR1BRL` reader"]
pub type R = crate::R<Lfsr1brlSpec>;
#[doc = "Register `LFSR1BRL` writer"]
pub type W = crate::W<Lfsr1brlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 65535"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Vallsb {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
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
            65535 => Some(Vallsb::Allones),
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
pub type VallsbW<'a, REG> = crate::FieldWriter<'a, REG, 16, Vallsb>;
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
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn vallsb(&self) -> VallsbR {
        VallsbR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn vallsb(&mut self) -> VallsbW<Lfsr1brlSpec> {
        VallsbW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lfsr1brl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lfsr1brl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Lfsr1brlSpec;
impl crate::RegisterSpec for Lfsr1brlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lfsr1brl::R`](R) reader structure"]
impl crate::Readable for Lfsr1brlSpec {}
#[doc = "`write(|w| ..)` method takes [`lfsr1brl::W`](W) writer structure"]
impl crate::Writable for Lfsr1brlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LFSR1BRL to value 0xffff"]
impl crate::Resettable for Lfsr1brlSpec {
    const RESET_VALUE: u32 = 0xffff;
}
