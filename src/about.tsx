import { useState, useEffect, useRef } from "react";
import Container from "react-bootstrap/Container";
import Alert from "react-bootstrap/Alert";
import Row from "react-bootstrap/Row";
import Image from "react-bootstrap/Image";
import Col from "react-bootstrap/Col";
import Button from "react-bootstrap/Button";
import Modal from "react-bootstrap/Modal";
import logo from "./logo.png";
import { useNavigate } from "react-router";

function About() {
  const navigate = useNavigate();
  return (
    <Container>
      <Row>
        <Col></Col>
        <Col md={4}>
          <center>
            <h1>The Simplest ID3 Editor</h1>
            <Image src={logo} width="300" height="300" />
          </center>
        </Col>
        <Col></Col>
      </Row>
      <Row>
        <Col></Col>
        <Col md="4">
          <p>This is a minimalistic ID3 editor for MP3 files. </p>
          <p>It is free and open-source and will stay like that forever. </p>
          <p>
            If you find any bugs or want to contribute please head to its GitHub
            repository:{" "}
            <a href="https://github.com/gabrielfalcao/mp3-tag-editor/">
              https://github.com/gabrielfalcao/mp3-tag-editor
            </a>
          </p>
        </Col>
        <Col></Col>
      </Row>
      <Row>
        <Col></Col>
        <Col md="4">
          <center>
            Original author: Gabriel Falcão &lt;gabrielteratos@gmail.com&gt;
          </center>
        </Col>
        <Col></Col>
      </Row>
      <Row>
        <Col></Col>
        <Col md="4">
          <center>License: GPLv3</center>
        </Col>
        <Col></Col>
      </Row>
      <Row>
        <Col></Col>

        <Col md="4">
          <center>
            <Button
              variant="success"
              onClick={(e) => {
                navigate("/");
              }}
            >
              Back
            </Button>
          </center>
        </Col>
        <Col></Col>
      </Row>
    </Container>
  );
}

export default About;
