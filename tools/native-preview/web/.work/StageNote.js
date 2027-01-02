import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-stage-note weft-text",
  style: {
    font: "var(--weft-type-callout)",
    color: "var(--weft-color-fgMuted)",
    "align-items": "flex-start",
    width: "100%",
    "padding-inline": "var(--weft-space-fine18)",
    "text-align": "center"
  }
};
export default _defineComponent({
  __name: "StageNote",
  props: {
    text: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("span", _hoisted_1, _toDisplayString(props.text), 1);
    };
  }
});
