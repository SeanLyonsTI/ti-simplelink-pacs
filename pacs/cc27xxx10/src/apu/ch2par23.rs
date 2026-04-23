#[doc = "Register `CH2PAR23` reader"]
pub type R = crate::R<Ch2par23Spec>;
#[doc = "Register `CH2PAR23` writer"]
pub type W = crate::W<Ch2par23Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Par2 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Par2> for u16 {
    #[inline(always)]
    fn from(variant: Par2) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Par2 {
    type Ux = u16;
}
impl crate::IsEnum for Par2 {}
#[doc = "Field `PAR2` reader - Internal. Only to be used through TI provided API."]
pub type Par2R = crate::FieldReader<Par2>;
impl Par2R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Par2> {
        match self.bits {
            65535 => Some(Par2::Allones),
            0 => Some(Par2::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Par2::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Par2::Allzeros
    }
}
#[doc = "Field `PAR2` writer - Internal. Only to be used through TI provided API."]
pub type Par2W<'a, REG> = crate::FieldWriter<'a, REG, 16, Par2>;
impl<'a, REG> Par2W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Par2::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Par2::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Par3 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Par3> for u16 {
    #[inline(always)]
    fn from(variant: Par3) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Par3 {
    type Ux = u16;
}
impl crate::IsEnum for Par3 {}
#[doc = "Field `PAR3` reader - Internal. Only to be used through TI provided API."]
pub type Par3R = crate::FieldReader<Par3>;
impl Par3R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Par3> {
        match self.bits {
            65535 => Some(Par3::Allones),
            0 => Some(Par3::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Par3::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Par3::Allzeros
    }
}
#[doc = "Field `PAR3` writer - Internal. Only to be used through TI provided API."]
pub type Par3W<'a, REG> = crate::FieldWriter<'a, REG, 16, Par3>;
impl<'a, REG> Par3W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Par3::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Par3::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn par2(&self) -> Par2R {
        Par2R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn par3(&self) -> Par3R {
        Par3R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn par2(&mut self) -> Par2W<Ch2par23Spec> {
        Par2W::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn par3(&mut self) -> Par3W<Ch2par23Spec> {
        Par3W::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch2par23::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch2par23::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch2par23Spec;
impl crate::RegisterSpec for Ch2par23Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch2par23::R`](R) reader structure"]
impl crate::Readable for Ch2par23Spec {}
#[doc = "`write(|w| ..)` method takes [`ch2par23::W`](W) writer structure"]
impl crate::Writable for Ch2par23Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CH2PAR23 to value 0"]
impl crate::Resettable for Ch2par23Spec {
    const RESET_VALUE: u32 = 0;
}
