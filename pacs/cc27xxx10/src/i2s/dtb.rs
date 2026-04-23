#[doc = "Register `DTB` reader"]
pub type R = crate::R<DtbSpec>;
#[doc = "Register `DTB` writer"]
pub type W = crate::W<DtbSpec>;
#[doc = "The field controls the select of DTB\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Sel {
    #[doc = "3: {12{1'b0},aif_words_sampled, aif_word_loaded, aif_output_en, aif_input_en}"]
    Sel3 = 3,
    #[doc = "2: Samplestamp XCNT(16 bits)"]
    Sel2 = 2,
    #[doc = "1: Samplestamp WCNT(16 bits)"]
    Sel1 = 1,
    #[doc = "0: None is selected"]
    Sel0 = 0,
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(variant: Sel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Sel {
    type Ux = u8;
}
impl crate::IsEnum for Sel {}
#[doc = "Field `SEL` reader - The field controls the select of DTB"]
pub type SelR = crate::FieldReader<Sel>;
impl SelR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Sel {
        match self.bits {
            3 => Sel::Sel3,
            2 => Sel::Sel2,
            1 => Sel::Sel1,
            0 => Sel::Sel0,
            _ => unreachable!(),
        }
    }
    #[doc = "{12{1'b0},aif_words_sampled, aif_word_loaded, aif_output_en, aif_input_en}"]
    #[inline(always)]
    pub fn is_sel_3(&self) -> bool {
        *self == Sel::Sel3
    }
    #[doc = "Samplestamp XCNT(16 bits)"]
    #[inline(always)]
    pub fn is_sel_2(&self) -> bool {
        *self == Sel::Sel2
    }
    #[doc = "Samplestamp WCNT(16 bits)"]
    #[inline(always)]
    pub fn is_sel_1(&self) -> bool {
        *self == Sel::Sel1
    }
    #[doc = "None is selected"]
    #[inline(always)]
    pub fn is_sel_0(&self) -> bool {
        *self == Sel::Sel0
    }
}
#[doc = "Field `SEL` writer - The field controls the select of DTB"]
pub type SelW<'a, REG> = crate::FieldWriter<'a, REG, 2, Sel, crate::Safe>;
impl<'a, REG> SelW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "{12{1'b0},aif_words_sampled, aif_word_loaded, aif_output_en, aif_input_en}"]
    #[inline(always)]
    pub fn sel_3(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Sel3)
    }
    #[doc = "Samplestamp XCNT(16 bits)"]
    #[inline(always)]
    pub fn sel_2(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Sel2)
    }
    #[doc = "Samplestamp WCNT(16 bits)"]
    #[inline(always)]
    pub fn sel_1(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Sel1)
    }
    #[doc = "None is selected"]
    #[inline(always)]
    pub fn sel_0(self) -> &'a mut crate::W<REG> {
        self.variant(Sel::Sel0)
    }
}
impl R {
    #[doc = "Bits 0:1 - The field controls the select of DTB"]
    #[inline(always)]
    pub fn sel(&self) -> SelR {
        SelR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - The field controls the select of DTB"]
    #[inline(always)]
    #[must_use]
    pub fn sel(&mut self) -> SelW<DtbSpec> {
        SelW::new(self, 0)
    }
}
#[doc = "Digital test bus control\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dtb::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dtb::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DtbSpec;
impl crate::RegisterSpec for DtbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dtb::R`](R) reader structure"]
impl crate::Readable for DtbSpec {}
#[doc = "`write(|w| ..)` method takes [`dtb::W`](W) writer structure"]
impl crate::Writable for DtbSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DTB to value 0"]
impl crate::Resettable for DtbSpec {
    const RESET_VALUE: u32 = 0;
}
