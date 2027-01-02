import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, normalizeStyle as _normalizeStyle, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-circle-ways weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-md)", width: "100%" }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", flex: "1 1 0%", "min-width": "0", "justify-content": "center" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", flex: "1 1 0%", "min-width": "0", "justify-content": "center" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_8 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_9 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", flex: "1 1 0%", "min-width": "0", "justify-content": "center" }
};
const _hoisted_10 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_11 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_12 = {
  key: 0,
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)" }
};
const _hoisted_13 = ["aria-label"];
const _hoisted_14 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 800,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_15 = {
  class: "weft-zstack",
  style: { "align-items": "flex-start", flex: "1 1 0%", "min-width": "0" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "CircleWays",
  props: {
    earnsLabel: { type: String, required: true },
    watchedWorth: { type: String, required: true },
    watchedPer: { type: String, required: true },
    answeredWorth: { type: String, required: true },
    answeredPer: { type: String, required: true },
    givenWorth: { type: String, required: true },
    givenPer: { type: String, required: true },
    perks: { type: Array, required: false, default: () => [] },
    member: { type: Boolean, required: false, default: false },
    superLevel: { type: String, required: true },
    superLabel: { type: String, required: true },
    superShare: { type: Number, required: false, default: 0 },
    superHeld: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" },
          "aria-label": props.earnsLabel
        }, [
          _createElementVNode("div", _hoisted_3, [
            _createVNode(Icon, {
              name: "clock",
              tint: "var(--weft-color-fg)",
              size: 16
            }),
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.watchedWorth), 1),
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.watchedPer), 1)
          ]),
          _createElementVNode("div", _hoisted_6, [
            _createVNode(Icon, {
              name: "message",
              tint: "var(--weft-color-fg)",
              size: 16
            }),
            _createElementVNode("span", _hoisted_7, _toDisplayString(props.answeredWorth), 1),
            _createElementVNode("span", _hoisted_8, _toDisplayString(props.answeredPer), 1)
          ]),
          _createElementVNode("div", _hoisted_9, [
            _createVNode(Icon, {
              name: "coins",
              tint: "var(--weft-color-warning)",
              size: 16
            }),
            _createElementVNode("span", _hoisted_10, _toDisplayString(props.givenWorth), 1),
            _createElementVNode("span", _hoisted_11, _toDisplayString(props.givenPer), 1)
          ])
        ], 8, _hoisted_2),
        !(props.perks.length === 0) ? (_openBlock(), _createElementBlock("div", _hoisted_12, [
          (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.perks, (perk) => {
            return _openBlock(), _createElementBlock("div", {
              key: perk,
              class: "weft-hstack",
              style: { gap: "var(--weft-space-xs)" }
            }, [
              _createVNode(Icon, {
                name: "check-circle",
                tint: props.member ? "var(--weft-color-accent)" : "var(--weft-color-fgSubtle)",
                size: 16
              }, null, 8, ["tint"]),
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-caption)",
                  color: props.member ? "var(--weft-color-fg)" : "var(--weft-color-fgMuted)"
                })
              }, _toDisplayString(perk), 5)
            ]);
          }), 128))
        ])) : _createCommentVNode("v-if", true),
        _createElementVNode("div", {
          class: "weft-hstack",
          style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" },
          "aria-label": props.superLabel
        }, [
          _createElementVNode("div", {
            class: "weft-zstack",
            style: _normalizeStyle({
              width: "28px",
              flex: "none",
              height: "28px",
              background: props.superHeld ? "var(--weft-color-warning)" : "var(--weft-color-warningSoft)",
              "border-radius": "var(--weft-radius-pill)"
            })
          }, [
            _createVNode(Icon, {
              name: "crown",
              tint: props.superHeld ? "var(--weft-color-onAccent)" : "var(--weft-color-warning)",
              size: 14
            }, null, 8, ["tint"])
          ], 4),
          _createElementVNode("span", _hoisted_14, _toDisplayString(props.superLevel), 1),
          _createElementVNode("div", _hoisted_15, [
            _cache[1] || (_cache[1] = _createElementVNode("div", {
              class: "weft-hstack",
              style: {
                gap: "var(--weft-space-none)",
                width: "100%",
                height: "6px",
                background: "var(--weft-color-surface2)",
                "border-radius": "var(--weft-radius-pill)",
                "justify-content": "center"
              }
            }, [
              _createElementVNode("div", { class: "weft-spacer" })
            ], -1)),
            _createElementVNode("div", {
              class: "weft-hstack",
              style: _normalizeStyle({
                gap: "var(--weft-space-none)",
                width: `${props.superShare * 100}%`,
                height: "6px",
                background: "var(--weft-color-warning)",
                "border-radius": "var(--weft-radius-pill)"
              })
            }, [..._cache[0] || (_cache[0] = [
              _createElementVNode("div", { class: "weft-spacer" }, null, -1)
            ])], 4)
          ])
        ], 8, _hoisted_13)
      ]);
    };
  }
});
