#[doc = "Register `MODPREAMBLE` reader"]
pub type R = crate::R<ModpreambleSpec>;
#[doc = "Register `MODPREAMBLE` writer"]
pub type W = crate::W<ModpreambleSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Word {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Word> for u16 {
    #[inline(always)]
    fn from(variant: Word) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Word {
    type Ux = u16;
}
impl crate::IsEnum for Word {}
#[doc = "Field `WORD` reader - Internal. Only to be used through TI provided API."]
pub type WordR = crate::FieldReader<Word>;
impl WordR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Word> {
        match self.bits {
            65535 => Some(Word::Allones),
            0 => Some(Word::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Word::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Word::Allzeros
    }
}
#[doc = "Field `WORD` writer - Internal. Only to be used through TI provided API."]
pub type WordW<'a, REG> = crate::FieldWriter<'a, REG, 16, Word>;
impl<'a, REG> WordW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Word::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Word::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn word(&self) -> WordR {
        WordR::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn word(&mut self) -> WordW<ModpreambleSpec> {
        WordW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`modpreamble::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`modpreamble::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ModpreambleSpec;
impl crate::RegisterSpec for ModpreambleSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`modpreamble::R`](R) reader structure"]
impl crate::Readable for ModpreambleSpec {}
#[doc = "`write(|w| ..)` method takes [`modpreamble::W`](W) writer structure"]
impl crate::Writable for ModpreambleSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MODPREAMBLE to value 0"]
impl crate::Resettable for ModpreambleSpec {
    const RESET_VALUE: u32 = 0;
}
