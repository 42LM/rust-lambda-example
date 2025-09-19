FROM public.ecr.aws/lambda/provided:al2

RUN yum install -y gcc
COPY . /tmp
WORKDIR /tmp

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

RUN cargo build --release

# Copy the binary to the Lambda runtime directory
RUN cp target/release/rust_lambda_example ${LAMBDA_RUNTIME_DIR}/bootstrap

# Set the CMD to your handler
CMD ["bootstrap"]
