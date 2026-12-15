"""Chains split into one-hop questions the Evaluate core already judges."""

from docta_orchestrator.models.decompose import bridges, split_chain
from docta_orchestrator.search import Hit

LIVES = Hit("s1", "Notes on Orlan Teste", "Orlan Teste lives in Varnelle.", 0.9)
GUILD = Hit("s2", "Register", "Orlan Teste is a member of the Amber Guild.", 0.9)
FOUNDING = Hit("s3", "Annals of Varnelle", "Varnelle was founded in 1432.", 0.9)


def test_a_chain_names_its_link_and_subject():
    chain = split_chain("In what year was the city where Orlan Teste lives founded?")
    assert (chain.link, chain.subject) == ("lives_in", "Orlan Teste")


def test_the_first_hop_is_the_link_question_train_shows():
    chain = split_chain("What year was the guild that Orlan Teste belongs to founded in?")
    assert chain.first_hop == "Which guild does Orlan Teste belong to?"


def test_the_second_hop_keeps_the_question_with_the_bridge_in_place_of_the_link():
    # The outer wording stays: a held-out phrasing remains held out.
    chain = split_chain("What population does the city where Brask is based have?")
    assert chain.link == "based_in"
    assert chain.second_hop("Varnelle") == "What population does Varnelle have?"


def test_a_question_without_a_link_is_no_chain():
    assert split_chain("In what year was Varnelle founded?") is None
    assert split_chain("Which was founded earlier, Varnelle or Brask?") is None


def test_each_bridge_comes_with_the_sources_that_reveal_it():
    chain = split_chain("In what year was the city where Orlan Teste lives founded?")
    found = bridges(chain, (LIVES, GUILD, FOUNDING))
    assert found == {"Varnelle": (LIVES,), "Amber Guild": (GUILD,)}


def test_a_bridge_comes_with_its_sentence_not_the_rest_of_its_source():
    chain = split_chain("In what year was the city where Orlan Teste lives founded?")
    both = Hit(
        "s4", "Notes", "Orlan Teste lives in Varnelle. Orlan Teste is a member of Amber.", 0.9
    )
    found = bridges(chain, (both,))
    assert [h.body for h in found["Amber"]] == ["Orlan Teste is a member of Amber."]
    assert found["Amber"][0].source_id == "s4"


def test_every_seen_link_wording_splits():
    # experiments/link-wordings: six seen wordings per link, all read by the rules.
    from docta_orchestrator.models.templates import CHAIN_LINKS

    for link, wordings in CHAIN_LINKS.items():
        assert len(wordings) == 6, link
        for w in wordings:
            q = "In what year was " + w.replace("{s}", "Orlan Teste") + " founded?"
            chain = split_chain(q)
            assert chain is not None and chain.link == link and chain.subject == "Orlan Teste", q
