#[doc = "Register `FDIV` reader"]
pub type R = crate::R<FdivSpec>;
#[doc = "Register `FDIV` writer"]
pub type W = crate::W<FdivSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Rnd {
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Neare = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Awayz = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Nearu = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Ninf = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pinf = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Zero = 1,
}
impl From<Rnd> for u8 {
    #[inline(always)]
    fn from(variant: Rnd) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Rnd {
    type Ux = u8;
}
impl crate::IsEnum for Rnd {}
#[doc = "Field `RND` reader - Internal. Only to be used through TI provided API."]
pub type RndR = crate::FieldReader<Rnd>;
impl RndR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Rnd> {
        match self.bits {
            6 => Some(Rnd::Neare),
            5 => Some(Rnd::Awayz),
            4 => Some(Rnd::Nearu),
            3 => Some(Rnd::Ninf),
            2 => Some(Rnd::Pinf),
            1 => Some(Rnd::Zero),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_neare(&self) -> bool {
        *self == Rnd::Neare
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_awayz(&self) -> bool {
        *self == Rnd::Awayz
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_nearu(&self) -> bool {
        *self == Rnd::Nearu
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ninf(&self) -> bool {
        *self == Rnd::Ninf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pinf(&self) -> bool {
        *self == Rnd::Pinf
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rnd::Zero
    }
}
#[doc = "Field `RND` writer - Internal. Only to be used through TI provided API."]
pub type RndW<'a, REG> = crate::FieldWriter<'a, REG, 3, Rnd>;
impl<'a, REG> RndW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn neare(self) -> &'a mut crate::W<REG> {
        self.variant(Rnd::Neare)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn awayz(self) -> &'a mut crate::W<REG> {
        self.variant(Rnd::Awayz)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn nearu(self) -> &'a mut crate::W<REG> {
        self.variant(Rnd::Nearu)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ninf(self) -> &'a mut crate::W<REG> {
        self.variant(Rnd::Ninf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pinf(self) -> &'a mut crate::W<REG> {
        self.variant(Rnd::Pinf)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zero(self) -> &'a mut crate::W<REG> {
        self.variant(Rnd::Zero)
    }
}
impl R {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rnd(&self) -> RndR {
        RndR::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rnd(&mut self) -> RndW<FdivSpec> {
        RndW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fdiv::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fdiv::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FdivSpec;
impl crate::RegisterSpec for FdivSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fdiv::R`](R) reader structure"]
impl crate::Readable for FdivSpec {}
#[doc = "`write(|w| ..)` method takes [`fdiv::W`](W) writer structure"]
impl crate::Writable for FdivSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FDIV to value 0"]
impl crate::Resettable for FdivSpec {
    const RESET_VALUE: u32 = 0;
}
