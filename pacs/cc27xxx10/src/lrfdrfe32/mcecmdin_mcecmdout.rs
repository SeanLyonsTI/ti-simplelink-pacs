#[doc = "Register `MCECMDIN_MCECMDOUT` reader"]
pub type R = crate::R<McecmdinMcecmdoutSpec>;
#[doc = "Register `MCECMDIN_MCECMDOUT` writer"]
pub type W = crate::W<McecmdinMcecmdoutSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum McecmdoutVal {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<McecmdoutVal> for u8 {
    #[inline(always)]
    fn from(variant: McecmdoutVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for McecmdoutVal {
    type Ux = u8;
}
impl crate::IsEnum for McecmdoutVal {}
#[doc = "Field `MCECMDOUT_VAL` reader - Internal. Only to be used through TI provided API."]
pub type McecmdoutValR = crate::FieldReader<McecmdoutVal>;
impl McecmdoutValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<McecmdoutVal> {
        match self.bits {
            15 => Some(McecmdoutVal::Allones),
            0 => Some(McecmdoutVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == McecmdoutVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == McecmdoutVal::Allzeros
    }
}
#[doc = "Field `MCECMDOUT_VAL` writer - Internal. Only to be used through TI provided API."]
pub type McecmdoutValW<'a, REG> = crate::FieldWriter<'a, REG, 4, McecmdoutVal>;
impl<'a, REG> McecmdoutValW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(McecmdoutVal::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(McecmdoutVal::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum McecmdinVal {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Allones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<McecmdinVal> for u8 {
    #[inline(always)]
    fn from(variant: McecmdinVal) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for McecmdinVal {
    type Ux = u8;
}
impl crate::IsEnum for McecmdinVal {}
#[doc = "Field `MCECMDIN_VAL` reader - Internal. Only to be used through TI provided API."]
pub type McecmdinValR = crate::FieldReader<McecmdinVal>;
impl McecmdinValR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<McecmdinVal> {
        match self.bits {
            15 => Some(McecmdinVal::Allones),
            0 => Some(McecmdinVal::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == McecmdinVal::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == McecmdinVal::Allzeros
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mcecmdout_val(&self) -> McecmdoutValR {
        McecmdoutValR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mcecmdin_val(&self) -> McecmdinValR {
        McecmdinValR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mcecmdout_val(&mut self) -> McecmdoutValW<McecmdinMcecmdoutSpec> {
        McecmdoutValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcecmdin_mcecmdout::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcecmdin_mcecmdout::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McecmdinMcecmdoutSpec;
impl crate::RegisterSpec for McecmdinMcecmdoutSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcecmdin_mcecmdout::R`](R) reader structure"]
impl crate::Readable for McecmdinMcecmdoutSpec {}
#[doc = "`write(|w| ..)` method takes [`mcecmdin_mcecmdout::W`](W) writer structure"]
impl crate::Writable for McecmdinMcecmdoutSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCECMDIN_MCECMDOUT to value 0"]
impl crate::Resettable for McecmdinMcecmdoutSpec {
    const RESET_VALUE: u32 = 0;
}
