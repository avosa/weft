import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-zstack",
  style: {
    "align-items": "flex-end",
    flex: "1 1 0%",
    "min-width": "0",
    height: "44px",
    background: "var(--weft-color-onMediaHairline)",
    "border-radius": "var(--weft-radius-sm)"
  }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums",
    height: "44px",
    "align-content": "center"
  }
};
const _hoisted_4 = {
  class: "weft-zstack",
  style: {
    "align-items": "flex-end",
    flex: "1 1 0%",
    "min-width": "0",
    height: "44px",
    background: "var(--weft-color-onMediaHairline)",
    "border-radius": "var(--weft-radius-sm)"
  }
};
const _hoisted_5 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums",
    height: "44px",
    "align-content": "center"
  }
};
const _hoisted_6 = {
  class: "weft-zstack",
  style: {
    "align-items": "flex-end",
    flex: "1 1 0%",
    "min-width": "0",
    height: "44px",
    background: "var(--weft-color-onMediaHairline)",
    "border-radius": "var(--weft-radius-sm)"
  }
};
const _hoisted_7 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums",
    height: "44px",
    "align-content": "center"
  }
};
const _hoisted_8 = {
  class: "weft-zstack",
  style: {
    "align-items": "flex-end",
    flex: "1 1 0%",
    "min-width": "0",
    height: "44px",
    background: "var(--weft-color-onMediaHairline)",
    "border-radius": "var(--weft-radius-sm)"
  }
};
const _hoisted_9 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums",
    height: "44px",
    "align-content": "center"
  }
};
const _hoisted_10 = {
  class: "weft-zstack",
  style: {
    "align-items": "flex-end",
    flex: "1 1 0%",
    "min-width": "0",
    height: "44px",
    background: "var(--weft-color-onMediaHairline)",
    "border-radius": "var(--weft-radius-sm)"
  }
};
const _hoisted_11 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums",
    height: "44px",
    "align-content": "center"
  }
};
export default _defineComponent({
  __name: "BestFiveBars",
  props: {
    v1: { type: String, required: false, default: "" },
    v2: { type: String, required: false, default: "" },
    v3: { type: String, required: false, default: "" },
    v4: { type: String, required: false, default: "" },
    v5: { type: String, required: false, default: "" },
    s1: { type: Number, required: false, default: 0 },
    s2: { type: Number, required: false, default: 0 },
    s3: { type: Number, required: false, default: 0 },
    s4: { type: Number, required: false, default: 0 },
    s5: { type: Number, required: false, default: 0 },
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-best-five-bars weft-hstack",
        style: { gap: "var(--weft-space-snug)", width: "100%", "justify-content": "center" },
        "aria-label": props.label,
        role: "group"
      }, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "100%",
              height: `${44 * props.s1}px`,
              background: "var(--weft-color-irisMid)",
              "justify-content": "center"
            })
          }, [..._cache[0] || (_cache[0] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.v1), 1)
        ]),
        _createElementVNode("div", _hoisted_4, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "100%",
              height: `${44 * props.s2}px`,
              background: "var(--weft-color-irisMid)",
              "justify-content": "center"
            })
          }, [..._cache[1] || (_cache[1] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("span", _hoisted_5, _toDisplayString(props.v2), 1)
        ]),
        _createElementVNode("div", _hoisted_6, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "100%",
              height: `${44 * props.s3}px`,
              background: "var(--weft-color-irisMid)",
              "justify-content": "center"
            })
          }, [..._cache[2] || (_cache[2] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("span", _hoisted_7, _toDisplayString(props.v3), 1)
        ]),
        _createElementVNode("div", _hoisted_8, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "100%",
              height: `${44 * props.s4}px`,
              background: "var(--weft-color-irisMid)",
              "justify-content": "center"
            })
          }, [..._cache[3] || (_cache[3] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("span", _hoisted_9, _toDisplayString(props.v4), 1)
        ]),
        _createElementVNode("div", _hoisted_10, [
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              width: "100%",
              height: `${44 * props.s5}px`,
              background: "var(--weft-color-irisMid)",
              "justify-content": "center"
            })
          }, [..._cache[4] || (_cache[4] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4),
          _createElementVNode("span", _hoisted_11, _toDisplayString(props.v5), 1)
        ])
      ], 8, _hoisted_1);
    };
  }
});
