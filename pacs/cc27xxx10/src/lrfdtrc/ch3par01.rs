#[doc = "Register `CH3PAR01` reader"]
pub type R = crate::R<Ch3par01Spec>;
#[doc = "Register `CH3PAR01` writer"]
pub type W = crate::W<Ch3par01Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Par0 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Par0> for u16 {
    #[inline(always)]
    fn from(variant: Par0) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Par0 {
    type Ux = u16;
}
impl crate::IsEnum for Par0 {}
#[doc = "Field `PAR0` reader - Internal. Only to be used through TI provided API."]
pub type Par0R = crate::FieldReader<Par0>;
impl Par0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Par0> {
        match self.bits {
            65535 => Some(Par0::Allones),
            0 => Some(Par0::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Par0::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Par0::Allzeros
    }
}
#[doc = "Field `PAR0` writer - Internal. Only to be used through TI provided API."]
pub type Par0W<'a, REG> = crate::FieldWriter<'a, REG, 16, Par0>;
impl<'a, REG> Par0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Par0::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Par0::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Par1 {
    #[doc = "65535: Internal. Only to be used through TI provided API."]
    Allones = 65535,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Par1> for u16 {
    #[inline(always)]
    fn from(variant: Par1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Par1 {
    type Ux = u16;
}
impl crate::IsEnum for Par1 {}
#[doc = "Field `PAR1` reader - Internal. Only to be used through TI provided API."]
pub type Par1R = crate::FieldReader<Par1>;
impl Par1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Par1> {
        match self.bits {
            65535 => Some(Par1::Allones),
            0 => Some(Par1::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Par1::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Par1::Allzeros
    }
}
#[doc = "Field `PAR1` writer - Internal. Only to be used through TI provided API."]
pub type Par1W<'a, REG> = crate::FieldWriter<'a, REG, 16, Par1>;
impl<'a, REG> Par1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u16>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Par1::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Par1::Allzeros)
    }
}
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn par0(&self) -> Par0R {
        Par0R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn par1(&self) -> Par1R {
        Par1R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn par0(&mut self) -> Par0W<Ch3par01Spec> {
        Par0W::new(self, 0)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn par1(&mut self) -> Par1W<Ch3par01Spec> {
        Par1W::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`ch3par01::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`ch3par01::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ch3par01Spec;
impl crate::RegisterSpec for Ch3par01Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ch3par01::R`](R) reader structure"]
impl crate::Readable for Ch3par01Spec {}
#[doc = "`write(|w| ..)` method takes [`ch3par01::W`](W) writer structure"]
impl crate::Writable for Ch3par01Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets CH3PAR01 to value 0"]
impl crate::Resettable for Ch3par01Spec {
    const RESET_VALUE: u32 = 0;
}
