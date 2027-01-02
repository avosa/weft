import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, Fragment as _Fragment } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = ["src"];
const _hoisted_3 = {
  class: "weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-xxs)",
    padding: "var(--weft-space-sm)",
    width: "100%"
  }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_5 = {
  key: 1,
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xs)",
    padding: "var(--weft-space-sm)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_6 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const SiteMark = { name: "SiteMark", render: () => null };
export default _defineComponent({
  __name: "LinkCard",
  props: {
    site: { type: String, required: true },
    title: { type: [String, null], required: false },
    detail: { type: [String, null], required: false },
    pictureUrl: { type: [String, null], required: false },
    iconUrl: { type: [String, null], required: false },
    mine: { type: Boolean, required: false, default: false }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-link-card weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
        "aria-label": props.site
      }, [
        _createElementVNode("div", {
          class: "weft-vstack",
          style: _normalizeStyle({
            "align-items": "flex-start",
            gap: "var(--weft-space-none)",
            background: props.mine ? "var(--weft-color-onAccentSoft)" : "var(--weft-color-surface2)",
            "border-radius": "var(--weft-radius-lg)"
          })
        }, [
          props.pictureUrl !== undefined ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
            _createElementVNode("img", {
              class: "weft-image",
              src: props.pictureUrl ?? undefined,
              style: { "object-fit": "cover", "aspect-ratio": 1.78, width: "100%" },
              "aria-hidden": "true"
            }, null, 8, _hoisted_2),
            _createElementVNode("div", _hoisted_3, [
              _createElementVNode("div", _hoisted_4, [
                _createVNode(SiteMark, {
                  iconUrl: props.iconUrl,
                  site: props.site,
                  large: false
                }, null, 8, ["iconUrl", "site"]),
                _createElementVNode("span", {
                  class: "weft-text",
                  style: _normalizeStyle({
                    font: "var(--weft-type-caption)",
                    color: props.mine ? "var(--weft-color-onAccent)" : "var(--weft-color-fgMuted)",
                    "--weft-line-limit": 1
                  })
                }, _toDisplayString(props.site), 5)
              ]),
              props.title !== undefined ? (_openBlock(), _createElementBlock("span", {
                key: 0,
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-callout)",
                  color: props.mine ? "var(--weft-color-onAccent)" : "var(--weft-color-fg)",
                  "--weft-line-limit": 2
                })
              }, _toDisplayString(props.title ?? ""), 5)) : _createCommentVNode("v-if", true),
              props.detail !== undefined ? (_openBlock(), _createElementBlock("span", {
                key: 1,
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-caption)",
                  color: props.mine ? "var(--weft-color-onAccent)" : "var(--weft-color-fgMuted)",
                  "--weft-line-limit": 1
                })
              }, _toDisplayString(props.detail ?? ""), 5)) : _createCommentVNode("v-if", true)
            ])
          ], 64)) : (_openBlock(), _createElementBlock("div", _hoisted_5, [
            _createVNode(SiteMark, {
              iconUrl: props.iconUrl,
              site: props.site,
              large: true
            }, null, 8, ["iconUrl", "site"]),
            _createElementVNode("div", _hoisted_6, [
              props.title !== undefined ? (_openBlock(), _createElementBlock("span", {
                key: 0,
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-callout)",
                  color: props.mine ? "var(--weft-color-onAccent)" : "var(--weft-color-fg)",
                  "--weft-line-limit": 2
                })
              }, _toDisplayString(props.title ?? ""), 5)) : _createCommentVNode("v-if", true),
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-caption)",
                  color: props.mine ? "var(--weft-color-onAccent)" : "var(--weft-color-fgMuted)",
                  "--weft-line-limit": 1
                })
              }, _toDisplayString(props.site), 5)
            ])
          ]))
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
