import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-section-label weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    "font-weight": 700,
    color: "var(--weft-color-fgMuted)",
    "align-items": "flex-start",
    "padding-top": "var(--weft-space-fine14)",
    "padding-bottom": "var(--weft-space-snug)",
    "padding-inline": "var(--weft-space-xxs)",
    width: "100%",
    "text-align": "center"
  }
};
export default _defineComponent({
  __name: "SectionLabel",
  props: {
    word: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("span", _hoisted_1, _toDisplayString(props.word), 1);
    };
  }
});
