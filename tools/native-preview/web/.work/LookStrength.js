import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = ["aria-label", "aria-valuetext"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 500, color: "var(--weft-color-onMediaMuted)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 700, color: "var(--weft-color-onMedia)" }
};
const _hoisted_5 = {
  class: "weft-zstack",
  style: { height: "24px", flex: "none", width: "100%" }
};
export default _defineComponent({
  __name: "LookStrength",
  props: {
    label: { type: String, required: true },
    reading: { type: String, required: true },
    through: { type: Number, required: true },
    ticks: { type: Number, required: false, default: 51 },
    run: { type: Number, required: false, default: 260 },
    step: { type: Number, required: false, default: 50 }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-look-strength weft-vstack",
        style: { gap: "var(--weft-space-xxs)", height: "44px", "justify-content": "center", width: "100%" },
        "aria-label": props.label,
        "aria-valuetext": props.reading,
        role: "group"
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.label), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.reading), 1)
        ]),
        _createElementVNode("div", _hoisted_5, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              transform: `translate(${props.run / 2 - props.through * props.run}px, 0px)`
            })
          }, [
            (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.ticks, (_, at) => {
              return _openBlock(), _createElementBlock("div", {
                key: at,
                class: "weft-zstack",
                style: _normalizeStyle({ width: `${props.run / props.step}px`, flex: "none" })
              }, [
                _createElementVNode("div", {
                  class: "weft-zstack",
                  style: _normalizeStyle({
                    width: "1.5px",
                    height: `${at % 5 === 0 ? 16 : 9}px`,
                    background: at % 5 === 0 ? "var(--weft-color-onMedia)" : "var(--weft-color-onMediaMuted)"
                  })
                }, [..._cache[0] || (_cache[0] = [
                  _createElementVNode("div", { class: "weft-spacer" }, null, -1)
                ])], 4)
              ], 4);
            }), 128))
          ], 4),
          _cache[1] || (_cache[1] = _createElementVNode("div", {
            class: "weft-zstack",
            style: {
              width: "4px",
              height: "24px",
              background: "var(--weft-color-onMedia)",
              "border-radius": "var(--weft-radius-sm)"
            }
          }, [
            _createElementVNode("div", { class: "weft-spacer" })
          ], -1))
        ])
      ], 8, _hoisted_1);
    };
  }
});
